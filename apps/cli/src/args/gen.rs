//! `hirzla gen`: the settings of the generator from its options.

use hirzla_core::generator::{rules, Profile, Spec};
use hirzla_core::proto::classes;

use super::spec::{flag, value, Opt, Parsed};
use super::{number, Command};

/// Options of `gen`.
pub(super) const GEN_OPTIONS: &[Opt] = &[
    flag("--stdout"),
    value("--mode"),
    value("--profil"),
    flag("--sans-minuscules"),
    flag("--sans-majuscules"),
    flag("--sans-chiffres"),
    flag("--sans-symboles"),
    value("--min"),
    value("--symboles"),
    value("--exclure"),
    flag("--sans-ambigus"),
    flag("--memes-touches"),
    flag("--sans-repetition"),
    flag("--lettre-en-tete"),
    flag("--sans-suite"),
    value("--separateur"),
    flag("--majuscule"),
    value("--chiffres"),
    value("--modele"),
];

/// Settings of `gen` from its size, its flags and its valued options. An option that
/// does not belong to the mode is refused here; bounds are checked by the core.
fn gen_spec(
    size: Option<u32>,
    has: &dyn Fn(&str) -> bool,
    values: &[(&str, String)],
) -> Result<Spec, String> {
    let value = |name: &str| {
        values
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    };
    let given = |name: &str| has(name) || value(name).is_some();
    // Everything but `--stdout`, to tell which options a mode may not take.
    let settings = &GEN_OPTIONS[1..];
    let only = |mode: &str, allowed: &[&str]| -> Result<(), String> {
        match settings
            .iter()
            .map(|o| o.name)
            .find(|o| given(o) && !allowed.contains(o) && *o != "--mode")
        {
            Some(o) => Err(tr!("args.not_for_mode", option = o, mode = mode)),
            None => Ok(()),
        }
    };

    if let Some(id) = value("--profil") {
        only("--profil", &["--profil"])?;
        if size.is_some() || given("--mode") {
            return Err(tr!("args.profile_fixed"));
        }
        return Profile::from_id(id).map(Profile::spec).ok_or_else(|| {
            tr!(
                "args.unknown_profile",
                profiles = Profile::ALL.map(Profile::id).join(", ")
            )
        });
    }

    let mut rule_mask = 0;
    for (flag, bit) in [
        ("--sans-ambigus", rules::NO_AMBIGUOUS),
        ("--memes-touches", rules::SAME_KEYS),
        ("--sans-repetition", rules::NO_REPEAT),
        ("--lettre-en-tete", rules::START_LETTER),
        ("--sans-suite", rules::NO_SEQUENCE),
    ] {
        if has(flag) {
            rule_mask |= bit;
        }
    }
    let digits = value("--chiffres")
        .map(|v| number(v, "--chiffres"))
        .transpose()?
        .unwrap_or(0);
    let mode = match value("--mode") {
        Some(m) => m,
        None if given("--modele") => "modele",
        None => "caracteres",
    };
    match mode {
        "caracteres" => {
            only(
                mode,
                &[
                    "--sans-minuscules",
                    "--sans-majuscules",
                    "--sans-chiffres",
                    "--sans-symboles",
                    "--min",
                    "--symboles",
                    "--exclure",
                    "--sans-ambigus",
                    "--memes-touches",
                    "--sans-repetition",
                    "--lettre-en-tete",
                ],
            )?;
            let families = [
                ("--sans-minuscules", classes::LOWER),
                ("--sans-majuscules", classes::UPPER),
                ("--sans-chiffres", classes::DIGITS),
                ("--sans-symboles", classes::SYMBOLS),
            ];
            let mut mask = classes::ALL;
            for (flag, bit) in families {
                if has(flag) {
                    mask &= !bit;
                }
            }
            let minimums = match value("--min") {
                // One of each chosen family, as before.
                None => families.map(|(_, bit)| u8::from(mask & bit != 0)),
                Some(v) => {
                    let parts: Vec<&str> = v.split(',').collect();
                    let parts: [&str; 4] = parts.try_into().map_err(|_| tr!("args.min"))?;
                    let mut minimums = [0u8; 4];
                    for (slot, part) in minimums.iter_mut().zip(parts) {
                        *slot = number(part, "--min")?;
                    }
                    minimums
                }
            };
            Ok(Spec::Characters {
                length: size.unwrap_or(24),
                classes: mask,
                minimums,
                symbols: value("--symboles").map(str::to_owned),
                excluded: value("--exclure").unwrap_or_default().to_owned(),
                rules: rule_mask,
            })
        }
        "phrase" => {
            only(mode, &["--separateur", "--majuscule", "--chiffres"])?;
            let mut separator = value("--separateur").unwrap_or("-").chars();
            let (Some(separator), None) = (separator.next(), separator.next()) else {
                return Err(tr!("args.separator"));
            };
            Ok(Spec::Passphrase {
                words: size.unwrap_or(6),
                separator,
                capitalize: has("--majuscule"),
                digits,
            })
        }
        "prononcable" => {
            only(mode, &["--majuscule", "--chiffres", "--sans-ambigus"])?;
            Ok(Spec::Pronounceable {
                syllables: size.unwrap_or(9),
                capitalize: has("--majuscule"),
                digits,
                rules: rule_mask,
            })
        }
        "pin" => {
            only(mode, &["--sans-repetition", "--sans-suite"])?;
            Ok(Spec::Pin {
                length: size.unwrap_or(6),
                rules: rule_mask,
            })
        }
        "modele" => {
            only(
                mode,
                &[
                    "--modele",
                    "--symboles",
                    "--exclure",
                    "--sans-ambigus",
                    "--memes-touches",
                    "--sans-repetition",
                ],
            )?;
            if size.is_some() {
                return Err(tr!("args.pattern_size"));
            }
            Ok(Spec::Template {
                template: value("--modele")
                    .ok_or_else(|| tr!("args.pattern_needed"))?
                    .to_owned(),
                symbols: value("--symboles").map(str::to_owned),
                excluded: value("--exclure").unwrap_or_default().to_owned(),
                rules: rule_mask,
            })
        }
        _ => Err(tr!("args.bad_mode")),
    }
}

/// `"gen"`.
pub(super) fn gen(p: &Parsed) -> Result<Command, String> {
    p.max_positional(1)?;
    let size = p
        .positional
        .first()
        .map(|l| number(l, "TAILLE"))
        .transpose()?;
    let mut values = Vec::new();
    for o in GEN_OPTIONS {
        if let Some(v) = p.one(o.name)? {
            values.push((o.name, v));
        }
    }
    let spec = gen_spec(size, &|name| p.has(name), &values)?;
    Ok(Command::Gen {
        spec,
        stdout: p.has("--stdout"),
    })
}
