//! Slices of Unicode codepoints for languages with large character sets.
//!
//! A language such as Japanese has too many characters for a text to need more than a few of
//! them, and those few are scattered over the codepoints. A slice is a set of codepoints that
//! are likely to be needed together, and the slices of a language divide its characters so
//! that a text needs only some of the slices.

#[cfg(test)]
mod tests;

include!(concat!(env!("OUT_DIR"), "/data.rs"));

/// A context.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Context {}

struct Record {
    code: &'static str,
    name: &'static str,
    scripts: &'static [&'static str],
    // The total number of codepoints in the slices.
    total: usize,
    slices: &'static [&'static [[u32; 2]]],
}

/// A language.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Language {
    /// The BCP 47 tag.
    pub code: &'static str,
    /// The proper name in English.
    pub name: &'static str,
    /// The ISO 15924 codes of the scripts that the language is written in, each being one that
    /// codepoints belong to, as in `Hani`, `Hira`, and `Kana` for Japanese rather than `Jpan`.
    /// The codes are sorted.
    pub scripts: &'static [&'static str],
    /// The total number of codepoints in the language.
    pub total: usize,
}

impl Context {
    /// Iterate over all languages along with their slices, each of which is given by the ranges
    /// of its Unicode codepoints.
    ///
    /// The languages are sorted by code. The slices of a language are sorted by priority, with
    /// the one that a text is most likely to need coming first, and a codepoint belongs to one
    /// of them only. Each range is closed, containing both the first and the last codepoint. The
    /// ranges of a slice are sorted and do not overlap.
    pub fn iter(&self) -> impl Iterator<Item = (Language, &'static [&'static [[u32; 2]]])> + use<> {
        DATA.iter().map(|record| {
            let language = Language {
                code: record.code,
                name: record.name,
                scripts: record.scripts,
                total: record.total,
            };
            (language, record.slices)
        })
    }
}
