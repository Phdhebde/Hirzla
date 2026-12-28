#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::time::Instant;

use proptest::prelude::*;

use super::*;
use crate::folder::{Folder, Folders};
use crate::model::Stamp;
use crate::secret::{Login, SecretState, SecretType};

fn z(s: &str) -> Zeroizing<String> {
    Zeroizing::new(s.to_owned())
}

fn stamp() -> Stamp {
    Stamp {
        lamport: 1,
        member: [0; 16],
        device: [0; 16],
    }
}

fn number(n: usize) -> Id16 {
    (n as u128).to_be_bytes()
}

fn entry(n: usize, title: &str) -> IndexEntry {
    IndexEntry {
        secret_id: number(n),
        secret_type: SecretType::Password,
        heads: vec![],
        title: z(title),
        username: None,
        hosts: vec![],
        tags: vec![],
        favorite: false,
        state: SecretState::Active,
        updated: stamp(),
        folder: None,
        apps: vec![],
        logins: vec![],
    }
}

fn shelf(name: &str, entries: Vec<IndexEntry>) -> Shelf {
    Shelf {
        locker: [9; 16],
        name: z(name),
        folders: FolderTree::default(),
        entries,
    }
}

fn titled(titles: &[&str]) -> Vec<Shelf> {
    let entries = titles.iter().enumerate().map(|(n, t)| entry(n, t));
    vec![shelf("Personnel", entries.collect())]
}

/// Titles found, and whether they are suggestions.
fn find(shelves: Vec<Shelf>, query: &str) -> (Vec<String>, bool) {
    let f = search(shelves, query);
    let titles = f.entries.iter().map(|(_, e)| e.title.to_string());
    (titles.collect(), f.suggested)
}

#[test]
fn case_and_accents_do_not_count_in_the_five_languages() {
    for (title, queries) in [
        ("Impôts", &["impot", "IMPÔTS", "impo\u{302}ts"][..]),
        ("Œuvre d’art", &["oeuvre", "œuvre", "d'art"]),
        ("Straßenverkehrsamt", &["strasse", "STRASSE", "straße"]),
        ("Müller Büro", &["muller", "buro müller"]),
        ("Contraseña del niño", &["contrasena", "nino", "NIÑO"]),
        ("Città di Forlì", &["citta", "forli città"]),
        ("Electricity bill", &["ELECTRICITY", "bill elec"]),
        ("Łódź", &["lodz"]),
        ("İstanbul", &["istanbul"]),
        ("ＡＢＣ", &["abc"]),
    ] {
        for q in queries {
            let found = find(titled(&["Zzz", title]), q);
            assert_eq!(found, (vec![title.to_owned()], false), "{q}");
        }
    }
}

#[test]
fn words_are_looked_for_one_by_one_in_any_order() {
    let all = ["Paie Groupe Martin", "Paie Groupe Durand", "Martin perso"];
    let (found, suggested) = find(titled(&all), "martin paie");
    assert_eq!(found, ["Paie Groupe Martin"]);
    assert!(!suggested);
    // Every word is needed: nothing is dropped to find something.
    assert_eq!(find(titled(&all), "martin paie zurich"), (vec![], false));
}

#[test]
fn the_names_of_the_locker_and_of_its_folders_count() {
    let (parent, child, gone) = ([1; 16], [2; 16], [3; 16]);
    let folder = |name: &str, parent, deleted| Folder {
        name: (z(name), stamp()),
        parent: (parent, stamp()),
        deleted: (deleted, stamp()),
    };
    let folders: Folders = [
        (parent, folder("Trésorerie", None, false)),
        (child, folder("Prêts", Some(parent), false)),
        (gone, folder("Archives", None, true)),
    ]
    .into();
    let shelves = || {
        let mut inside = entry(1, "Banque postale");
        inside.folder = Some(child);
        let mut orphan = entry(2, "Banque verte");
        orphan.folder = Some(gone);
        let mut compta = shelf("Comptabilité", vec![inside, orphan]);
        compta.folders = FolderTree::of(&folders);
        vec![compta, shelf("Personnel", vec![entry(3, "Banque")])]
    };
    let titles = |q| find(shelves(), q).0;
    assert_eq!(titles("compta banque"), ["Banque postale", "Banque verte"]);
    assert_eq!(titles("banque tresorerie prets"), ["Banque postale"]);
    assert!(titles("archives").is_empty());
    assert_eq!(
        titles("banque"),
        ["Banque", "Banque postale", "Banque verte"]
    );
}

#[test]
fn the_most_relevant_comes_first() {
    let mut other = entry(0, "Aaa");
    other.username = Some(z("mail@example.org"));
    let mut entries = vec![other];
    for (n, t) in [
        "Hotmail", "Webmail", "Pro mail", "e-mail", "Mail pro", "Mail",
    ]
    .into_iter()
    .enumerate()
    {
        entries.push(entry(n + 1, t));
    }
    assert_eq!(
        find(vec![shelf("Personnel", entries)], "mail").0,
        ["Mail", "Mail pro", "e-mail", "Pro mail", "Hotmail", "Webmail", "Aaa"]
    );
    // Several words: the worst placed one decides first. Accents do not move a title.
    assert_eq!(
        find(titled(&["Zèbre", "Écran", "Eau", "Fil"]), "").0,
        ["Eau", "Écran", "Fil", "Zèbre"]
    );
    // A word that starts later in the title is seen even after an occurrence inside another.
    assert_eq!(rank_in_title("hotmail mail", "mail"), Some(Rank::WordStart));
}

#[test]
fn a_typing_mistake_is_only_a_suggestion() {
    let all = ["Banque postale", "Boulangerie", "Facebook", "Impôts"];
    for (q, title) in [
        ("banqeu", "Banque postale"),     // swapped
        ("bnaque", "Banque postale"),     // swapped
        ("baque", "Banque postale"),      // missing
        ("bannque", "Banque postale"),    // added
        ("banaue pos", "Banque postale"), // changed, then a second word
        ("facebok", "Facebook"),
        ("impto", "Impôts"),
        ("bulangrie", "Boulangerie"),
    ] {
        assert_eq!(find(titled(&all), q), (vec![title.to_owned()], true), "{q}");
    }
    // Something matches exactly: no suggestion beside it.
    let both = titled(&["Banque", "Banaue"]);
    assert_eq!(find(both, "banaue"), (vec!["Banaue".to_owned()], false));
    // Only the nearest spelling is suggested.
    let near = titled(&["Boulangerie", "Boulangeria"]);
    assert_eq!(find(near, "boulangeriee").0, ["Boulangerie"]);
    // Nothing near: nothing.
    assert_eq!(find(titled(&all), "zurich"), (vec![], false));
}

#[test]
fn short_words_and_numbers_are_never_corrected() {
    for (title, q) in [
        ("srv01", "srv02"),
        ("10.20.4.12", "10.20.4.13"),
        ("Facture 2024", "2025"),
        ("NAS", "nsa"),
    ] {
        assert_eq!(find(titled(&[title]), q), (vec![], false), "{q}");
    }
    assert_eq!(find(titled(&["Abc"]), "?!").0.len(), 0);
}

/// The matcher before HIR-90: what it found must still be found.
fn literal(e: &IndexEntry, query: &str) -> bool {
    let q = query.to_lowercase();
    let hit = |s: &str| s.to_lowercase().contains(&q);
    hit(&e.title)
        || e.username.as_ref().is_some_and(|u| hit(u))
        || e.logins.iter().any(|l| hit(&l.value))
        || e.hosts.iter().any(|h| hit(h))
        || e.tags.iter().any(|t| hit(t))
}

/// Every login is searched, not its label; the one that was found is the one to show.
#[test]
fn other_logins_are_searched() {
    let mut shop = entry(1, "Boutique");
    shop.username = Some(z("camille"));
    shop.logins = vec![
        Login::new("Hélène@exemple.org", Some("adresse")),
        Login::new("06 12 34 56 78", Some("téléphone")),
    ];
    let logins = shop.logins.clone();
    let find = |q: &str| find(vec![shelf("Personnel", vec![shop.clone()])], q);
    assert_eq!(find("12 34 boutique"), (vec!["Boutique".into()], false));
    assert_eq!(find("helene"), (vec!["Boutique".into()], false));
    assert_eq!(find("helnee"), (vec!["Boutique".into()], true));
    assert_eq!(find("telephone"), (vec![], false));

    let shown = |q| login_found(q, Some("camille"), logins.iter().map(|l| l.value.as_str()));
    assert_eq!(shown("helene"), Some("Hélène@exemple.org"));
    assert_eq!(shown("boutique 06 12"), Some("06 12 34 56 78"));
    for q in ["", "camille", "boutique", "e"] {
        assert_eq!(shown(q), None, "{q}");
    }
}

/// Plain dynamic programming, to check [`mistakes`].
fn distance(a: &[char], b: &[char]) -> usize {
    let mut d = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            d[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let mut x = (d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]))
                    .min(d[i - 1][j] + 1)
                    .min(d[i][j - 1] + 1);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    x = x.min(d[i - 2][j - 2] + 1);
                }
                x
            };
        }
    }
    d[a.len()][b.len()]
}

const LETTERS: &str = "[a-cA-CéÉèôœŒßςΣİ’ @.\u{301}\u{327}가ﬁ0-1-]{0,12}";

proptest! {
    #[test]
    fn a_literal_match_is_never_lost(
        titles in prop::collection::vec(LETTERS, 1..6),
        user in LETTERS,
        tag in LETTERS,
        query in "[a-cA-CéÉèôœŒßςΣİ’ @.\u{301}가ﬁ0-1-]{0,3}",
    ) {
        let entries: Vec<IndexEntry> = titles
            .iter()
            .enumerate()
            .map(|(n, t)| {
                let mut e = entry(n, t);
                e.username = Some(z(&user));
                e.tags = vec![z(&tag)];
                e
            })
            .collect();
        let expected: Vec<Id16> = entries
            .iter()
            .filter(|e| literal(e, &query))
            .map(|e| e.secret_id)
            .collect();
        let found = search(vec![shelf("P", entries.clone())], &query);
        for id in &expected {
            prop_assert!(found.entries.iter().any(|(_, e)| e.secret_id == *id));
        }
        prop_assert!(expected.is_empty() || !found.suggested);
        // `List` and `Search` agree on what matches exactly.
        let mut listed: Vec<Id16> = matching(vec![shelf("P", entries)], &query)
            .iter()
            .map(|(_, e)| e.secret_id)
            .collect();
        let mut searched: Vec<Id16> = found.entries.iter().map(|(_, e)| e.secret_id).collect();
        listed.sort_unstable();
        searched.sort_unstable();
        prop_assert!(found.suggested && listed.is_empty() || listed == searched);
    }

    #[test]
    fn any_part_of_a_title_finds_it(title in "\\PC{1,20}", from in 0usize..20, len in 1usize..20) {
        let part: String = title.chars().skip(from).take(len).collect();
        let found = search(titled(&[&title]), &part);
        prop_assert!(found.entries.len() == 1 && !found.suggested);
    }

    #[test]
    fn mistakes_are_counted_as_the_plain_algorithm(a in "[a-c]{1,9}", b in "[a-c]{1,9}", max in 0usize..3) {
        let (a, letters): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
        let best = (0..=letters.len()).map(|n| distance(&a, &letters[..n])).min().unwrap();
        prop_assert_eq!(mistakes(&a, &b, max), (best <= max).then_some(best));
    }
}

/// 10 000 secrets (HIR-90): `cargo test --release -p hirzla-vault search_10_000 -- --ignored
/// --nocapture`.
#[test]
#[ignore = "measurement, not a check"]
#[allow(clippy::print_stdout)]
fn search_10_000() {
    let words = [
        "Banque", "Impôts", "Serveur", "Réseau", "Paie", "Groupe", "Martin", "Büro",
    ];
    let make = || {
        let entries = (0..10_000).map(|n| {
            let w = |k: usize| words[(n / k) % words.len()];
            let mut e = entry(n, &format!("{} {} {} {n}", w(1), w(8), w(64)));
            e.username = Some(z(&format!("prénom.nom{n}@exemple.fr")));
            e.hosts = vec![format!("app{n}.exemple.fr")];
            e.tags = vec![z("production"), z("Équipe infra")];
            e
        });
        vec![shelf("Comptabilité", entries.collect())]
    };
    for q in [
        "b",
        "impot",
        "martin paie",
        "compta banque 42",
        "banqeu",
        "serveru reseua martni",
    ] {
        let mut times: Vec<_> = (0..15)
            .map(|_| {
                let shelves = make();
                let start = Instant::now();
                let found = search(shelves, q);
                (start.elapsed(), found.entries.len(), found.suggested)
            })
            .collect();
        times.sort();
        println!("{q:24} median {:?} max {:?}", times[7], times[14].0);
    }
}
