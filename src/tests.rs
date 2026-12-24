use std::collections::BTreeSet;

use crate::Context;

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn iter() {
    let languages = Context::default().iter().collect::<Vec<_>>();
    let values = languages
        .iter()
        .map(|(language, slices)| {
            (
                language.code,
                language.name,
                language.scripts,
                language.total,
                slices.len(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        values,
        [
            ("ja", "Japanese", &["Hani", "Hira", "Kana"][..], 16591, 120),
            ("ko", "Korean", &["Hang", "Hani"], 17493, 120),
            ("zh", "Simplified Chinese", &["Hani"], 17671, 120),
            ("zh-Hant", "Traditional Chinese", &["Hani"], 17704, 120),
            ("zh-Hant-HK", "Hong Kong Chinese", &["Hani"], 21064, 120),
        ],
    );
}

#[test]
fn iter_codepoints() {
    for (language, slices) in Context::default().iter() {
        let mut codepoints = BTreeSet::new();
        for ranges in slices {
            assert!(!ranges.is_empty());
            assert!(ranges.iter().all(|[start, end]| start <= end));
            assert!(ranges.windows(2).all(|pair| pair[0][1] < pair[1][0]));
            // A codepoint belongs to one slice only.
            for codepoint in ranges.iter().flat_map(|&[start, end]| start..=end) {
                assert!(codepoints.insert(codepoint));
            }
        }
        assert_eq!(codepoints.len(), language.total);
    }
}

#[test]
fn iter_priority() {
    let languages = Context::default().iter().collect::<Vec<_>>();
    let find = |code: &str| ok!(languages.iter().find(|(language, _)| language.code == code)).1;
    let count = |ranges: &[[u32; 2]]| {
        ranges
            .iter()
            .map(|[start, end]| (end - start + 1) as usize)
            .sum::<usize>()
    };
    let index = |slices: &[&[[u32; 2]]], codepoint: u32| {
        ok!(slices.iter().position(|ranges| {
            ranges
                .iter()
                .any(|[start, end]| (*start..=*end).contains(&codepoint))
        }))
    };

    // The first slice has the syllabaries, and the second has the Latin letters.
    let slices = find("ja");
    assert_eq!(count(slices[0]), 176);
    assert_eq!(count(slices[1]), 134);
    assert_eq!(index(slices, 0x3042), 0);
    assert_eq!(index(slices, 0x30a2), 0);
    assert_eq!(index(slices, 0x41), 1);
    // A common character comes before a rare one.
    assert!(index(slices, 0x65e5) < index(slices, 0x25ee8));
    assert_eq!(index(slices, 0x25ee8), 119);

    let slices = find("ko");
    assert_eq!(count(slices[0]), 100);
    assert!(index(slices, 0xc774) < index(slices, 0xb220));
}
