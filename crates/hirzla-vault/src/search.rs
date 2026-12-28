//! Search in the index: the one rule shared by every caller (`docs/api-locale.md` § 33).
//!
//! Works on index data only (title, logins, hosts, tags, names of the locker and of its
//! folders), in memory: nothing is unsealed, stored or logged. Filling (exact host, exact
//! application) never goes through here.

use std::collections::BTreeMap;

use icu_normalizer::properties::CanonicalCombiningClassMapBorrowed;
use icu_normalizer::DecomposingNormalizerBorrowed;
use zeroize::Zeroizing;

use crate::folder::FolderTree;
use crate::model::Id16;
use crate::secret::IndexEntry;

/// A locker to search, with the secrets of it that may be shown.
pub struct Shelf {
    /// Locker.
    pub locker: Id16,
    /// Its name.
    pub name: Zeroizing<String>,
    /// Its folders.
    pub folders: FolderTree,
    /// Its secrets, already reduced to the states wanted.
    pub entries: Vec<IndexEntry>,
}

/// What a search found.
pub struct Found {
    /// Secrets with their locker, the most relevant first.
    pub entries: Vec<(Id16, IndexEntry)>,
    /// Nothing matches exactly: `entries` are near spellings, to show as suggestions.
    pub suggested: bool,
}

/// Where a word was found, the best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    TitleStart,
    WordStart,
    InTitle,
    Elsewhere,
}

/// How many words were found at each rank, the worst rank first: the smaller, the better.
type Score = [usize; 3];

/// Case-folded characters that Unicode does not decompose, as they are typed without them.
fn plain(c: char) -> Option<&'static str> {
    Some(match c {
        'ß' => "ss",
        'œ' => "oe",
        'æ' => "ae",
        'ø' => "o",
        'đ' | 'ð' => "d",
        'ł' => "l",
        'ı' => "i",
        'ς' => "σ",
        '’' => "'",
        _ => return None,
    })
}

/// Appends without leaving an unerased copy behind when the buffer grows.
fn push(out: &mut Zeroizing<String>, c: char) {
    if out.capacity() - out.len() < c.len_utf8() {
        let mut larger = Zeroizing::new(String::with_capacity(out.capacity() * 2 + 16));
        larger.push_str(out);
        *out = larger;
    }
    out.push(c);
}

/// `text` without case, accents nor compatibility forms. Works character by character, so
/// that a part of a text folds to a part of the folded text: no literal match is ever lost.
fn fold(text: &str) -> Zeroizing<String> {
    let mut out = Zeroizing::new(String::with_capacity(text.len()));
    if text.is_ascii() {
        out.push_str(text);
        out.make_ascii_lowercase();
        return out;
    }
    let marks = CanonicalCombiningClassMapBorrowed::new();
    let decomposed = DecomposingNormalizerBorrowed::new_nfkd().normalize_iter(text.chars());
    for c in decomposed.flat_map(char::to_lowercase) {
        if marks.get_u8(c) != 0 {
            continue;
        }
        match plain(c) {
            Some(s) => s.chars().for_each(|c| push(&mut out, c)),
            None => push(&mut out, c),
        }
    }
    out
}

/// The words of a folded text, without punctuation.
fn tokens(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
}

/// An entry with its searchable texts folded.
struct Candidate {
    locker: Id16,
    entry: IndexEntry,
    title: Zeroizing<String>,
    others: Vec<Zeroizing<String>>,
    /// Index in the list of places (names of the locker and of the folders).
    place: usize,
}

/// Every entry of `shelves`, folded, and the places they are in.
fn candidates(shelves: Vec<Shelf>) -> (Vec<Candidate>, Vec<Vec<Zeroizing<String>>>) {
    let mut out = Vec::with_capacity(shelves.iter().map(|s| s.entries.len()).sum());
    let mut places: Vec<Vec<Zeroizing<String>>> = Vec::new();
    for shelf in shelves {
        let name = fold(&shelf.name);
        let mut known: BTreeMap<Option<Id16>, usize> = BTreeMap::new();
        for entry in shelf.entries {
            let folder = shelf.folders.place(entry.folder);
            let place = *known.entry(folder).or_insert_with(|| {
                let path = shelf.folders.path(folder);
                places.push(
                    std::iter::once(name.clone())
                        .chain(path.into_iter().map(fold))
                        .collect(),
                );
                places.len() - 1
            });
            let others = entry
                .username
                .iter()
                .map(|u| fold(u))
                .chain(entry.logins.iter().map(|l| fold(&l.value)))
                .chain(entry.hosts.iter().map(|h| fold(h)))
                .chain(entry.tags.iter().map(|t| fold(t)))
                .collect();
            out.push(Candidate {
                locker: shelf.locker,
                title: fold(&entry.title),
                others,
                place,
                entry,
            });
        }
    }
    (out, places)
}

/// Where `word` is in `title`, at its best place.
fn rank_in_title(title: &str, word: &str) -> Option<Rank> {
    if title.starts_with(word) {
        return Some(Rank::TitleStart);
    }
    let mut from = 0;
    let mut best = None;
    while let Some(at) = title[from..].find(word).map(|n| from + n) {
        let before = title[..at].chars().next_back();
        if before.is_none_or(|c| !c.is_alphanumeric()) {
            return Some(Rank::WordStart);
        }
        best = Some(Rank::InTitle);
        from = at + title[at..].chars().next().map_or(1, char::len_utf8);
    }
    best
}

fn score(ranks: &[Rank]) -> Score {
    let n = |r: Rank| ranks.iter().filter(|x| **x == r).count();
    [n(Rank::Elsewhere), n(Rank::InTitle), n(Rank::WordStart)]
}

/// The score of an entry that holds every word, or `None`.
fn exact(c: &Candidate, place: &[Zeroizing<String>], words: &[Zeroizing<String>]) -> Option<Score> {
    let ranks: Option<Vec<Rank>> = words
        .iter()
        .map(|w| {
            rank_in_title(&c.title, w).or_else(|| {
                c.others
                    .iter()
                    .chain(place)
                    .any(|t| t.contains(w.as_str()))
                    .then_some(Rank::Elsewhere)
            })
        })
        .collect();
    ranks.map(|r| score(&r))
}

/// Mistakes accepted in a word: none in a short word nor in one that holds a digit, where a
/// near spelling names something else (`srv01`, `srv02`).
fn allowed(word: &[char]) -> usize {
    match word.len() {
        _ if word.iter().any(|c| c.is_numeric()) => 0,
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    }
}

/// Fewest mistakes (letter added, missing, changed, or two neighbours swapped) between `word`
/// and `token` or its beginning, if at most `max`.
fn mistakes(word: &[char], token: &str, max: usize) -> Option<usize> {
    // Columns: `word`. Rows: the characters of `token`; those too far to matter are not read.
    let mut before: Vec<usize> = Vec::new();
    let mut last: Vec<usize> = (0..=word.len()).collect();
    let mut best = word.len();
    let mut previous = None;
    for (i, t) in token.chars().take(word.len() + max).enumerate() {
        let mut row = Vec::with_capacity(word.len() + 1);
        row.push(i + 1);
        for (j, w) in word.iter().enumerate() {
            let mut d = (last[j] + usize::from(*w != t))
                .min(last[j + 1] + 1)
                .min(row[j] + 1);
            if i > 0 && j > 0 && previous == Some(*w) && word[j - 1] == t {
                d = d.min(before[j - 1] + 1);
            }
            row.push(d);
        }
        best = best.min(row[word.len()]);
        if row.iter().chain(&last).min().is_none_or(|m| *m > max) {
            break;
        }
        before = std::mem::replace(&mut last, row);
        previous = Some(t);
    }
    (best <= max).then_some(best)
}

/// Mistakes and rank of `word` in one text; `ranked` when the text is the title.
fn near_in(text: &str, word: &str, letters: &[char], ranked: bool) -> Option<(usize, Rank)> {
    let max = allowed(letters);
    let exact = if ranked {
        rank_in_title(text, word)
    } else {
        text.contains(word).then_some(Rank::Elsewhere)
    };
    if let Some(r) = exact {
        return Some((0, r));
    }
    if max == 0 {
        return None;
    }
    tokens(text)
        .enumerate()
        .filter_map(|(n, t)| {
            let rank = match (ranked, n) {
                (false, _) => Rank::Elsewhere,
                (true, 0) => Rank::TitleStart,
                (true, _) => Rank::WordStart,
            };
            mistakes(letters, t, max).map(|d| (d, rank))
        })
        .min()
}

/// The mistakes and the score of an entry near every word, or `None`.
fn near(
    c: &Candidate,
    place: &[Zeroizing<String>],
    words: &[(&str, Zeroizing<Vec<char>>)],
) -> Option<(usize, Score)> {
    let mut total = 0;
    let mut ranks = Vec::with_capacity(words.len());
    for (word, letters) in words {
        let (d, rank) = near_in(&c.title, word, letters, true)
            .into_iter()
            .chain(
                c.others
                    .iter()
                    .chain(place)
                    .filter_map(|t| near_in(t, word, letters, false)),
            )
            .min()?;
        total += d;
        ranks.push(rank);
    }
    Some((total, score(&ranks)))
}

/// Folded words of a query.
fn words_of(query: &str) -> Vec<Zeroizing<String>> {
    query
        .split_whitespace()
        .map(fold)
        .filter(|w| !w.is_empty())
        .collect()
}

/// The entries that hold every word of `query`, in any order of the words, in no particular
/// order of the entries. A query without a word matches everything.
#[must_use]
pub fn matching(shelves: Vec<Shelf>, query: &str) -> Vec<(Id16, IndexEntry)> {
    let words = words_of(query);
    let (all, places) = candidates(shelves);
    all.into_iter()
        .filter(|c| exact(c, &places[c.place], &words).is_some())
        .map(|c| (c.locker, c.entry))
        .collect()
}

/// The login of a secret to show beside a search: one of `others` when it holds more words of
/// `query` than the `main` one, which is then not what was found.
#[must_use]
pub fn login_found<'a>(
    query: &str,
    main: Option<&str>,
    others: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let words = words_of(query);
    let held = |login: &str| {
        let login = fold(login);
        words.iter().filter(|w| login.contains(w.as_str())).count()
    };
    let mut most = main.map_or(0, held);
    let mut best = None;
    for other in others {
        let n = held(other);
        if n > most {
            (most, best) = (n, Some(other));
        }
    }
    best
}

/// Sorted by `key`, then by title, then by identifier.
fn sorted<K: Ord>(mut hits: Vec<(K, Candidate)>) -> Vec<(Id16, IndexEntry)> {
    hits.sort_by(|(ka, a), (kb, b)| {
        ka.cmp(kb)
            .then_with(|| a.title.as_str().cmp(b.title.as_str()))
            .then_with(|| a.entry.secret_id.cmp(&b.entry.secret_id))
    });
    hits.into_iter().map(|(_, c)| (c.locker, c.entry)).collect()
}

/// Searches `shelves`: what [`matching`] finds, the most relevant first; when it finds
/// nothing, the nearest spellings, as suggestions.
#[must_use]
pub fn search(shelves: Vec<Shelf>, query: &str) -> Found {
    let words = words_of(query);
    let (all, places) = candidates(shelves);
    let mut hits = Vec::new();
    let mut rest = Vec::new();
    for c in all {
        match exact(&c, &places[c.place], &words) {
            Some(s) => hits.push((s, c)),
            // Only read again when nothing matches.
            None if hits.is_empty() => rest.push(c),
            None => {}
        }
    }
    if !hits.is_empty() {
        return Found {
            entries: sorted(hits),
            suggested: false,
        };
    }
    let parts: Vec<(&str, Zeroizing<Vec<char>>)> = words
        .iter()
        .flat_map(|w| tokens(w))
        .map(|t| {
            let mut letters = Zeroizing::new(Vec::with_capacity(t.len()));
            letters.extend(t.chars());
            (t, letters)
        })
        .collect();
    let mut close: Vec<((usize, Score), Candidate)> = Vec::new();
    if !parts.is_empty() {
        for c in rest {
            if let Some(s) = near(&c, &places[c.place], &parts) {
                close.push((s, c));
            }
        }
    }
    // The nearest spelling only: a second, further one is noise beside it.
    let nearest = close.iter().map(|((d, _), _)| *d).min();
    close.retain(|((d, _), _)| Some(*d) == nearest);
    Found {
        suggested: !close.is_empty(),
        entries: sorted(close),
    }
}

#[cfg(test)]
mod tests;
