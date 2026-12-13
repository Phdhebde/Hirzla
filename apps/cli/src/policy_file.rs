//! The file of `hirzla organisation proposer` (`docs/api-locale.md` § 27.5): UTF-8 text, one
//! section per account kind, `clé = valeur` lines. The parser is strict: an unknown section,
//! key or value, a value out of bounds, a duplicate, a line outside a section or without `=`,
//! and a file without any section are refused with the line number.

use std::collections::{BTreeMap, BTreeSet};

use hirzla_core::org::proto::{
    AccountKind, OrgRules, Rules, UpdateSource, APPROVAL_RANGE, AUTO_LOCK_RANGE, CLIPBOARD_RANGE,
    GRACE_RANGE, MAX_UNLOCK_METHODS,
};

/// Largest file read.
pub const MAX_FILE: u64 = 64 * 1024;

const KEYS: [&str; 11] = [
    "verrouillage_max",
    "verrouillage_veille",
    "verrouillage_session",
    "methodes",
    "presse_papiers_max",
    "approbation",
    "approbateur_distinct",
    "grace_max",
    "copie_entre_coffres",
    "export",
    "source_maj",
];

fn section(name: &str) -> Option<AccountKind> {
    match name {
        "interne" => Some(AccountKind::Internal),
        "prestataire" => Some(AccountKind::Contractor),
        "machine" => Some(AccountKind::Machine),
        _ => None,
    }
}

/// Unlock methods by name (`kind` of `docs/api-locale.md` § 21).
fn method(name: &str) -> Option<u64> {
    match name {
        "mot-de-passe" => Some(1),
        "tpm" => Some(2),
        "touchid" => Some(3),
        "fido2" => Some(4),
        "hello" => Some(5),
        "kit" => Some(6),
        "empreinte-android" => Some(7),
        "poste" => Some(8),
        _ => None,
    }
}

fn seconds(v: &str, range: &std::ops::RangeInclusive<u64>) -> Result<u64, String> {
    let n = (!v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
        .then(|| v.parse::<u64>().ok())
        .flatten()
        .filter(|n| range.contains(n));
    n.ok_or_else(|| {
        tr!(
            "policy.bad_seconds",
            value = v,
            min = range.start(),
            max = range.end()
        )
    })
}

fn yes_no(v: &str) -> Result<bool, String> {
    match v {
        "oui" => Ok(true),
        "non" => Ok(false),
        _ => Err(tr!("policy.bad_yes_no", value = v)),
    }
}

fn methods(v: &str) -> Result<Vec<u64>, String> {
    let mut out = BTreeSet::new();
    for name in v.split(',').map(str::trim) {
        let code = method(name).ok_or_else(|| tr!("policy.unknown_method", name = name))?;
        if !out.insert(code) {
            return Err(tr!("policy.duplicate_method", name = name));
        }
    }
    if out.len() > MAX_UNLOCK_METHODS {
        return Err(tr!("policy.too_many_methods", max = MAX_UNLOCK_METHODS));
    }
    Ok(out.into_iter().collect())
}

fn set(r: &mut Rules, key: &str, v: &str) -> Result<(), String> {
    match key {
        "verrouillage_max" => r.auto_lock_max_s = Some(seconds(v, &AUTO_LOCK_RANGE)?),
        "verrouillage_veille" => r.lock_on_sleep = Some(yes_no(v)?),
        "verrouillage_session" => r.lock_on_session_lock = Some(yes_no(v)?),
        "methodes" => r.unlock_methods = Some(methods(v)?),
        "presse_papiers_max" => r.clipboard_clear_max_s = Some(seconds(v, &CLIPBOARD_RANGE)?),
        "approbation" => {
            let a = match v {
                "0" => 0,
                "1" => 1,
                _ => return Err(tr!("policy.bad_approval", value = v)),
            };
            debug_assert!(APPROVAL_RANGE.contains(&a));
            r.approval = Some(a);
        }
        "approbateur_distinct" => r.approver_distinct = Some(yes_no(v)?),
        "grace_max" => r.grace_max_s = Some(seconds(v, &GRACE_RANGE)?),
        "copie_entre_coffres" => r.cross_vault_copy = Some(yes_no(v)?),
        "export" => r.export = Some(yes_no(v)?),
        // ADR 0094: « aucune » forbids the search for updates, an https:// address imposes it.
        "source_maj" => {
            r.update_source = Some(if v == "aucune" {
                UpdateSource::Forbidden
            } else {
                UpdateSource::parse(v).map_err(|_| tr!("policy.bad_update_source", value = v))?
            });
        }
        _ => return Err(tr!("policy.unknown_key", key = key)),
    }
    Ok(())
}

/// Reads the rules of the file.
///
/// # Errors
/// The first line refused, with its number and why, in the language of the interface.
pub fn parse(text: &str) -> Result<OrgRules, String> {
    let mut by_kind: BTreeMap<u64, Rules> = BTreeMap::new();
    let mut current: Option<(u64, BTreeSet<&str>)> = None;
    for (i, raw) in text.lines().enumerate() {
        let at = |why: String| tr!("policy.at_line", line = i + 1, why = why);
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let kind =
                section(name).ok_or_else(|| at(tr!("policy.unknown_section", name = name)))?;
            if by_kind.insert(kind.code(), Rules::default()).is_some() {
                return Err(at(tr!("policy.duplicate_section", name = name)));
            }
            current = Some((kind.code(), BTreeSet::new()));
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| at(tr!("policy.no_equals")))?;
        let (key, value) = (key.trim(), value.trim());
        let (kind, seen) = current
            .as_mut()
            .ok_or_else(|| at(tr!("policy.outside_section")))?;
        if !KEYS.contains(&key) {
            return Err(at(tr!("policy.unknown_key", key = key)));
        }
        if !seen.insert(key) {
            return Err(at(tr!("policy.duplicate_key", key = key)));
        }
        let rules = by_kind
            .get_mut(kind)
            .ok_or_else(|| at(tr!("policy.lost_section")))?;
        set(rules, key, value).map_err(at)?;
    }
    if by_kind.is_empty() {
        return Err(tr!("policy.no_section"));
    }
    Ok(OrgRules { by_kind })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn a_full_file_is_read() {
        let r = parse(
            "# Politique de l'organisation\n\
             [prestataire]\r\n\
             verrouillage_max = 300\n\
             verrouillage_veille = oui\n\
             verrouillage_session=non\n\
             methodes = mot-de-passe, kit ,fido2\n\
             presse_papiers_max = 20\n\
             approbation = 1\n\
             approbateur_distinct = oui\n\
             grace_max = 0\n\
             copie_entre_coffres = non\n\
             export = non\n\
             source_maj = https://maj.exemple.fr/hirzla/\n\
             \n\
             [interne]\n\
             source_maj = aucune\n\
             \n\
             [machine]\n\
             verrouillage_max = 86400\n",
        )
        .unwrap();
        assert_eq!(r.by_kind.len(), 3);
        assert_eq!(
            r.by_kind[&1],
            Rules {
                update_source: Some(UpdateSource::Forbidden),
                ..Rules::default()
            }
        );
        let p = &r.by_kind[&2];
        assert_eq!(
            p,
            &Rules {
                auto_lock_max_s: Some(300),
                lock_on_sleep: Some(true),
                lock_on_session_lock: Some(false),
                unlock_methods: Some(vec![1, 4, 6]),
                clipboard_clear_max_s: Some(20),
                approval: Some(1),
                approver_distinct: Some(true),
                grace_max_s: Some(0),
                cross_vault_copy: Some(false),
                export: Some(false),
                update_source: Some(UpdateSource::Imposed(
                    "https://maj.exemple.fr/hirzla/".to_owned()
                )),
                ..Rules::default()
            }
        );
        assert!(r.is_readable());
        assert_eq!(r.by_kind[&3].auto_lock_max_s, Some(86_400));
    }

    #[test]
    fn each_refusal_names_its_line() {
        let cases: &[(&str, &str)] = &[
            ("", "aucune section"),
            ("# rien\n\n", "aucune section"),
            ("verrouillage_max = 300", "ligne 1 : clé hors section"),
            ("[admin]", "ligne 1 : section inconnue"),
            ("[Prestataire]", "ligne 1 : section inconnue"),
            ("[ prestataire ]", "ligne 1 : section inconnue"),
            ("[interne]\n[interne]", "ligne 2 : section en double"),
            ("[interne]\nexport", "ligne 2 : ligne sans « = »"),
            ("[interne]\ncouleur = bleu", "ligne 2 : clé inconnue"),
            (
                "[interne]\nexport = non\nexport = oui",
                "ligne 3 : clé en double",
            ),
            ("[interne]\nexport = peut-être", "ligne 2 : valeur refusée"),
            ("[interne]\nexport = Non", "ligne 2 : valeur refusée"),
            (
                "[interne]\nexport = non # commentaire",
                "ligne 2 : valeur refusée",
            ),
            (
                "[interne]\nverrouillage_max = 29",
                "ligne 2 : valeur refusée",
            ),
            (
                "[interne]\nverrouillage_max = 86401",
                "ligne 2 : valeur refusée",
            ),
            (
                "[interne]\nverrouillage_max = -5",
                "ligne 2 : valeur refusée",
            ),
            (
                "[interne]\nverrouillage_max = 3e2",
                "ligne 2 : valeur refusée",
            ),
            ("[interne]\nverrouillage_max =", "ligne 2 : valeur refusée"),
            (
                "[interne]\npresse_papiers_max = 601",
                "ligne 2 : valeur refusée",
            ),
            ("[interne]\ngrace_max = 3601", "ligne 2 : valeur refusée"),
            ("[interne]\napprobation = 2", "ligne 2 : valeur refusée"),
            (
                "[interne]\nmethodes = fido2, sms",
                "ligne 2 : méthode inconnue",
            ),
            (
                "[interne]\nmethodes = kit, kit",
                "ligne 2 : méthode en double",
            ),
            ("[interne]\nmethodes =", "ligne 2 : méthode inconnue"),
            ("[interne]\nmethodes = fido2,", "ligne 2 : méthode inconnue"),
        ];
        for (text, start) in cases {
            let e = parse(text).unwrap_err();
            assert!(e.starts_with(start), "{text:?} → {e}");
        }
    }
}
