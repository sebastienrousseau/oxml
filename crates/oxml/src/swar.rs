// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 oxml. All rights reserved.

//! Byte scanning eight bytes at a time, in safe code.
//!
//! SIMD in a stable, safe form is not available to a crate that
//! forbids `unsafe`, so the wide scans here are SWAR ("SIMD within a
//! register"): eight input bytes loaded into a `u64` and tested with
//! ordinary integer arithmetic (Lamport 1975; the zero-byte form is
//! the one Mycroft popularised). Every mask below is **exact**: a set
//! high bit marks a byte that matches and no other, so the position of
//! the first match is its lowest set bit.
//!
//! The pass over the whole document that used to be four -- one for
//! `\r`, one for the `Char` production, one to count `<` and one to
//! copy -- is [`prescan`] here, one pass with an ASCII fast path.

use alloc::borrow::Cow;
use alloc::string::String;

use crate::xml::{Version, is_literal_char_for};

/// `0x01` in every byte.
const ONES: u64 = u64::from_le_bytes([0x01; 8]);
/// `0x80` in every byte: the bit a mask sets for a matching byte.
const HIGH: u64 = u64::from_le_bytes([0x80; 8]);
/// `0x7F` in every byte.
const LOW7: u64 = u64::from_le_bytes([0x7F; 8]);

/// `b` in every byte.
const fn splat(b: u8) -> u64 {
    ONES * b as u64
}

/// `0x80` in exactly the bytes of `x` that are zero.
///
/// Clearing the high bit first means the addition cannot carry out of
/// a byte, which is what makes the mask exact rather than the usual
/// "has a zero somewhere" approximation.
const fn zero_bytes(x: u64) -> u64 {
    !(((x & LOW7) + LOW7) | x | LOW7)
}

/// `0x80` in exactly the bytes of `v` equal to `b`.
pub(crate) const fn eq_mask(v: u64, b: u8) -> u64 {
    zero_bytes(v ^ splat(b))
}

/// The eight bytes at `at`, if there are eight.
pub(crate) fn word(bytes: &[u8], at: usize) -> Option<u64> {
    let chunk = bytes.get(at..at.checked_add(8)?)?;
    chunk.try_into().ok().map(u64::from_le_bytes)
}

/// The index of the lowest matching byte in a non-zero mask.
const fn first(mask: u64) -> usize {
    (mask.trailing_zeros() / 8) as usize
}

/// The first index at or after `from` whose byte `mask` marks in its
/// word and `hit` accepts on its own.
///
/// `mask` and `hit` must agree: `mask` is the word-wide form of `hit`.
pub(crate) fn find_by(
    bytes: &[u8],
    from: usize,
    mask: impl Fn(u64) -> u64,
    hit: impl Fn(u8) -> bool,
) -> Option<usize> {
    let mut at = from;
    while let Some(v) = word(bytes, at) {
        let m = mask(v);
        if m != 0 {
            return Some(at + first(m));
        }
        at += 8;
    }
    bytes
        .get(at..)?
        .iter()
        .position(|&b| hit(b))
        .map(|i| at + i)
}

/// What one pass over a document found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Prescan {
    /// Every character is legal and no line ending needs rewriting.
    /// Carries the number of `<` bytes, to size the node arena.
    Clean(usize),
    /// The first character the `Char` production forbids, and where.
    Illegal(usize, char),
    /// A line ending that normalisation would rewrite: the text must be
    /// normalised and scanned again before anything else is decided.
    LineEnd,
}

/// Whether every byte of an all-ASCII word is in `0x20..=0x7E`, the
/// range legal as written in both versions.
///
/// With every high bit clear, adding `0x60` sets a byte's high bit
/// exactly when the byte is at least `0x20`, and adding `0x01` exactly
/// when it is `0x7F`; neither sum can carry into the next byte.
const fn plain_ascii(v: u64) -> bool {
    v & HIGH == 0 && (v + splat(0x60)) & HIGH == HIGH && (v + ONES) & HIGH == 0
}

/// The `Char` check, the line-ending search and the `<` count, in one
/// pass.
///
/// With `stop_at_line_end`, the first `\r` -- or, in XML 1.1, NEL or
/// LINE SEPARATOR -- ends the pass with [`Prescan::LineEnd`]: offsets
/// past it would not be offsets into the normalised text, which is
/// where errors are reported. An illegal character before it is
/// reported as it stands, because nothing before it moves.
pub(crate) fn prescan(
    text: &str,
    version: Version,
    stop_at_line_end: bool,
) -> Prescan {
    let bytes = text.as_bytes();
    let lt = splat(b'<');
    let mut count = 0usize;
    let mut at = 0;
    loop {
        // The fast path: eight printable ASCII bytes need no decoding
        // and no per-byte test, only their `<` counted.
        while let Some(v) = word(bytes, at).filter(|v| plain_ascii(*v)) {
            count += zero_bytes(v ^ lt).count_ones() as usize;
            at += 8;
        }
        if at >= bytes.len() {
            return Prescan::Clean(count);
        }
        // One word's worth the slow way, then back to the fast path.
        let stop = (at + 8).min(bytes.len());
        while at < stop {
            match slow_char(text, at, version, stop_at_line_end) {
                Ok((len, is_lt)) => {
                    count += usize::from(is_lt);
                    at += len;
                }
                Err(found) => return found,
            }
        }
    }
}

/// Check the character at `at` the slow way: its length, and whether
/// it is `<`, or what the pass must stop for.
fn slow_char(
    text: &str,
    at: usize,
    version: Version,
    stop_at_line_end: bool,
) -> Result<(usize, bool), Prescan> {
    let c = text[at..].chars().next().unwrap_or_default();
    let ends_line = c == '\r'
        || (version == Version::V11 && matches!(c, '\u{85}' | '\u{2028}'));
    if ends_line && stop_at_line_end {
        return Err(Prescan::LineEnd);
    }
    if !is_literal_char_for(c, version) {
        return Err(Prescan::Illegal(at, c));
    }
    Ok((c.len_utf8(), c == '<'))
}

/// Whether a byte can start a line ending under `version`: `\r`, or
/// the lead byte of NEL (`C2 85`) or LINE SEPARATOR (`E2 80 A8`).
const fn line_end_lead(b: u8, version: Version) -> bool {
    b == b'\r' || (matches!(version, Version::V11) && (b == 0xC2 || b == 0xE2))
}

/// The word-wide form of [`line_end_lead`].
const fn line_end_mask(v: u64, version: Version) -> u64 {
    match version {
        Version::V10 => eq_mask(v, b'\r'),
        Version::V11 => eq_mask(v, b'\r') | eq_mask(v, 0xC2) | eq_mask(v, 0xE2),
    }
}

/// The length of the line ending at `at`, if one starts there.
fn line_end_at(rest: &[u8], version: Version) -> Option<usize> {
    let v11 = version == Version::V11;
    match rest {
        [b'\r', b'\n', ..] => Some(2),
        [b'\r', 0xC2, 0x85, ..] | [0xE2, 0x80, 0xA8, ..] if v11 => Some(3),
        [b'\r', ..] => Some(1),
        [0xC2, 0x85, ..] if v11 => Some(2),
        _ => None,
    }
}

/// The next line ending at or after `from`: where it starts and how
/// many bytes it spans.
fn next_line_end(
    bytes: &[u8],
    mut from: usize,
    version: Version,
) -> Option<(usize, usize)> {
    loop {
        let at = find_by(
            bytes,
            from,
            |v| line_end_mask(v, version),
            |b| line_end_lead(b, version),
        )?;
        if let Some(len) = line_end_at(&bytes[at..], version) {
            return Some((at, len));
        }
        // A `C2` or `E2` that leads some other character.
        from = at + 1;
    }
}

/// Translate line endings to `\n`, per XML 1.0 and 1.1 section 2.11.
///
/// XML 1.0 collapses `\r\n` and a lone `\r`. XML 1.1 adds NEL
/// (U+0085) and LINE SEPARATOR (U+2028), and treats `\r` followed by
/// NEL as one ending rather than two.
///
/// Borrows when there is nothing to change, which is the common case:
/// a document written on a Unix-like system contains no carriage
/// return at all and pays only for the scan. When something does
/// change, the text between line endings is copied a segment at a
/// time rather than a character at a time.
///
/// Character references are untouched, which is what the
/// specification requires. `&#xD;` is still markup at this point and
/// becomes a carriage return when the reference is expanded -- it is
/// the only way to write one that survives.
pub(crate) fn normalize_line_endings(
    input: &str,
    version: Version,
) -> Cow<'_, str> {
    let bytes = input.as_bytes();
    let Some(mut next) = next_line_end(bytes, 0, version) else {
        return Cow::Borrowed(input);
    };
    let mut out = String::with_capacity(input.len());
    let mut copied = 0;
    loop {
        let (at, len) = next;
        // Both ends are character boundaries: a line ending is a whole
        // character, or two.
        out.push_str(&input[copied..at]);
        out.push('\n');
        copied = at + len;
        match next_line_end(bytes, copied, version) {
            Some(found) => next = found,
            None => break,
        }
    }
    out.push_str(&input[copied..]);
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::borrow::ToOwned;
    use alloc::vec::Vec;
    use proptest::prelude::*;

    /// The normalisation this module replaced, character by character:
    /// the oracle the segment copy must agree with.
    fn reference_normalize(input: &str, version: Version) -> String {
        let mut out = String::with_capacity(input.len());
        let mut chars = input.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\r' => {
                    let paired = matches!(chars.peek(), Some('\n'))
                        || (version == Version::V11
                            && matches!(chars.peek(), Some('\u{85}')));
                    if paired {
                        let _ = chars.next();
                    }
                    out.push('\n');
                }
                '\u{85}' | '\u{2028}' if version == Version::V11 => {
                    out.push('\n');
                }
                other => out.push(other),
            }
        }
        out
    }

    /// The checks the single pass replaced, one pass each.
    fn reference_prescan(text: &str, version: Version) -> Prescan {
        if let Some((at, c)) = text
            .char_indices()
            .find(|(_, c)| !is_literal_char_for(*c, version))
        {
            return Prescan::Illegal(at, c);
        }
        Prescan::Clean(text.bytes().filter(|b| *b == b'<').count())
    }

    /// The pipeline a caller runs: scan, normalise only if asked to,
    /// scan the normalised text.
    fn pipeline(input: &str, version: Version) -> (String, Prescan) {
        match prescan(input, version, true) {
            Prescan::LineEnd => {
                let text = normalize_line_endings(input, version).into_owned();
                let again = prescan(&text, version, false);
                (text, again)
            }
            found => (input.to_owned(), found),
        }
    }

    fn versions() -> [Version; 2] {
        [Version::V10, Version::V11]
    }

    /// Characters chosen to sit on every edge the fast path has: the
    /// controls either side of the legal ones, `DEL`, the C1 range,
    /// NEL and LINE SEPARATOR, multi-byte and astral characters,
    /// `U+FFFE`, and the markup bytes.
    fn alphabet() -> Vec<char> {
        let mut v: Vec<char> = "\0\u{1}\t\n\r\u{b}\u{1f} <>&\"']]a~\u{7f}"
            .chars()
            .collect();
        v.extend([
            '\u{80}',
            '\u{84}',
            '\u{85}',
            '\u{86}',
            '\u{9f}',
            '\u{a0}',
            '\u{2028}',
            '\u{2029}',
            '\u{e9}',
            '\u{d7ff}',
            '\u{e000}',
            '\u{fffd}',
            '\u{fffe}',
            '\u{ffff}',
            '\u{10000}',
            '\u{1f600}',
        ]);
        v
    }

    fn arbitrary_text() -> impl Strategy<Value = String> {
        let alphabet = alphabet();
        let n = alphabet.len();
        // Runs of plain ASCII between the edge characters, so the fast
        // path engages and is left at every alignment.
        proptest::collection::vec((0..n, 0usize..20), 0..40).prop_map(
            move |parts| {
                let mut s = String::new();
                for (i, plain) in parts {
                    s.push(alphabet[i]);
                    s.extend(core::iter::repeat_n('x', plain));
                }
                s
            },
        )
    }

    /// Miri runs these too, where 2,000 cases would take hours and
    /// isolation forbids the `getcwd` that regression files need.
    fn config() -> ProptestConfig {
        if cfg!(miri) {
            ProptestConfig {
                failure_persistence: None,
                ..ProptestConfig::with_cases(4)
            }
        } else {
            ProptestConfig::with_cases(2_000)
        }
    }

    proptest! {
        #![proptest_config(config())]

        #[test]
        fn normalising_matches_the_character_loop(text in arbitrary_text()) {
            for version in versions() {
                let ours = normalize_line_endings(&text, version);
                let theirs = reference_normalize(&text, version);
                prop_assert_eq!(ours.as_ref(), theirs.as_str());
            }
        }

        #[test]
        fn one_pass_matches_the_separate_passes(text in arbitrary_text()) {
            for version in versions() {
                let normalized = reference_normalize(&text, version);
                let (ours, found) = pipeline(&text, version);
                // An illegal character ends the parse, so the text is
                // only compared when the pass found none.
                if matches!(found, Prescan::Clean(_)) {
                    prop_assert_eq!(&ours, &normalized);
                }
                prop_assert_eq!(found, reference_prescan(&normalized, version));
            }
        }

        #[test]
        fn arbitrary_strings_agree(text in any::<String>()) {
            for version in versions() {
                let normalized = reference_normalize(&text, version);
                let (ours, found) = pipeline(&text, version);
                // An illegal character ends the parse, so the text is
                // only compared when the pass found none.
                if matches!(found, Prescan::Clean(_)) {
                    prop_assert_eq!(&ours, &normalized);
                }
                prop_assert_eq!(found, reference_prescan(&normalized, version));
            }
        }
    }

    #[test]
    fn masks_are_exact_for_every_byte_value() {
        for b in 0..=255u8 {
            for other in [0u8, 1, 0x3c, 0x7f, 0x80, 0xc2, 0xff, b] {
                let v = u64::from_le_bytes([other, b, other, b, 0, 0xff, b, 1]);
                let mask = eq_mask(v, b);
                for (i, byte) in v.to_le_bytes().iter().enumerate() {
                    let bit = mask >> (i * 8 + 7) & 1 == 1;
                    assert_eq!(bit, *byte == b, "byte {b:#x} at {i} in {v:#x}");
                }
            }
        }
    }

    #[test]
    fn plain_ascii_is_exactly_the_printable_range() {
        for b in 0..=255u8 {
            let v = u64::from_le_bytes([
                b'a', b'a', b'a', b, b'a', b'a', b'a', b'a',
            ]);
            assert_eq!(plain_ascii(v), (0x20..=0x7e).contains(&b), "{b:#x}");
        }
    }

    #[test]
    fn an_illegal_character_before_a_line_end_is_reported_where_it_is() {
        assert_eq!(
            prescan("ab\u{1}\r\n", Version::V10, true),
            Prescan::Illegal(2, '\u{1}')
        );
        assert_eq!(
            prescan("ab\r\n\u{1}", Version::V10, true),
            Prescan::LineEnd
        );
    }

    #[test]
    fn nel_is_a_line_end_only_in_1_1() {
        assert_eq!(prescan("a\u{85}b", Version::V10, true), Prescan::Clean(0));
        assert_eq!(prescan("a\u{85}b", Version::V11, true), Prescan::LineEnd);
        assert_eq!(normalize_line_endings("\r\u{85}", Version::V11), "\n");
        assert_eq!(
            normalize_line_endings("\r\u{85}", Version::V10),
            "\n\u{85}"
        );
    }
}
