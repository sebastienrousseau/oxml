// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 oxml. All rights reserved.

//! The single pass over the input agrees with the passes it replaced.
//!
//! Line endings used to be normalised a character at a time over the
//! whole input, and the `Char` production checked afterwards over the
//! normalised text. Both now happen in one pass that copies nothing
//! unless a line ending needs rewriting. The specification defines
//! normalisation as happening "on input, before parsing", so the old
//! behaviour is easy to state: parsing a document gives exactly what
//! parsing its normalised text gives, errors and offsets included.
//! The normaliser below is the character loop the parser used to run,
//! kept here as the oracle.

use oxml::stream::Reader;
use oxml::{ErrorKind, parse, parse_bytes};
use proptest::prelude::*;

/// The line-ending normalisation the parser ran before the single
/// pass, character by character (XML 1.0 and 1.1 section 2.11).
fn reference_normalize(input: &str, v11: bool) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if matches!(chars.peek(), Some('\n'))
                    || (v11 && matches!(chars.peek(), Some('\u{85}')))
                {
                    let _ = chars.next();
                }
                out.push('\n');
            }
            '\u{85}' | '\u{2028}' if v11 => out.push('\n'),
            other => out.push(other),
        }
    }
    out
}

/// Everything a reader yields, ending in its error if it fails.
fn events(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    match Reader::new(input) {
        Err(e) => out.push(format!("{e:?}")),
        Ok(mut reader) => loop {
            match reader.next_event() {
                Ok(Some(event)) => {
                    out.push(format!("{event:?} @{}", reader.offset()));
                }
                Ok(None) => break,
                Err(e) => {
                    out.push(format!("{e:?}"));
                    break;
                }
            }
        },
    }
    out
}

/// Documents assembled from pieces that sit on every edge the single
/// pass has: line endings of both versions, characters either side of
/// the legal ranges, multi-byte names and text, markup the scan stops
/// at, and runs long enough for the eight-byte fast path to engage.
fn documents() -> impl Strategy<Value = (String, bool)> {
    let piece = prop_oneof![
        Just("<a>"),
        Just("</a>"),
        Just("<b x=\"1\r\n2\"/>"),
        Just("<é y='\u{2028}'>"),
        Just("</é>"),
        Just("<p:q xmlns:p=\"u\"/>"),
        Just("text that is long enough to use whole words"),
        Just("\r\n"),
        Just("\r"),
        Just("\n"),
        Just("\u{85}"),
        Just("\u{2028}"),
        Just("\r\u{85}"),
        Just("\u{1}"),
        Just("\u{7f}"),
        Just("\u{9f}"),
        Just("\u{fffe}"),
        Just("é"),
        Just("\u{1f600}"),
        Just("]]>"),
        Just("]]"),
        Just("&amp;"),
        Just("&#xD;"),
        Just("<![CDATA[c\r\nd]]>"),
        Just("<!--c\r-->"),
        Just("<?pi d\r?>"),
    ];
    let declaration = prop_oneof![
        Just(("", false)),
        Just(("<?xml version=\"1.0\"?>", false)),
        Just(("<?xml version=\"1.1\"?>", true)),
        Just(("<?xml version=\"1.1\"\r\n?>", true)),
    ];
    (
        declaration,
        proptest::collection::vec(piece, 0..40),
        0usize..3,
    )
        .prop_map(|((decl, v11), pieces, nest)| {
            let mut doc = String::from(decl);
            doc.push_str(&"<r>".repeat(nest + 1));
            for p in pieces {
                doc.push_str(p);
            }
            doc.push_str(&"</r>".repeat(nest + 1));
            (doc, v11)
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    /// The tree is the tree of the normalised text, and an error is the
    /// error at the same offset.
    #[test]
    fn a_tree_is_the_tree_of_its_normalised_text((doc, v11) in documents()) {
        let normalized = reference_normalize(&doc, v11);
        prop_assert_eq!(
            format!("{:?}", parse(&doc)),
            format!("{:?}", parse(&normalized))
        );
    }

    /// The reader agrees in the same way, event by event.
    #[test]
    fn events_are_the_events_of_the_normalised_text((doc, v11) in documents()) {
        let normalized = reference_normalize(&doc, v11);
        prop_assert_eq!(events(&doc), events(&normalized));
    }

    /// An illegal character is reported at the first place the
    /// character-by-character check finds one in the normalised text.
    #[test]
    fn an_illegal_character_is_found_where_the_old_check_found_it(
        (doc, v11) in documents()
    ) {
        let normalized = reference_normalize(&doc, v11);
        let illegal = normalized.char_indices().find(|&(_, c)| {
            let legal = matches!(c,
                '\t' | '\n' | '\r'
                | '\u{20}'..='\u{D7FF}'
                | '\u{E000}'..='\u{FFFD}'
                | '\u{10000}'..='\u{10FFFF}');
            let restricted = v11 && matches!(c, '\u{7F}'..='\u{84}' | '\u{86}'..='\u{9F}');
            !legal || restricted
        });
        if let Some((at, c)) = illegal {
            let e = parse(&doc).expect_err("an illegal character");
            prop_assert_eq!(e.kind, ErrorKind::IllegalCharacter(c));
            prop_assert_eq!(e.offset, at);
        }
    }

    /// The bytes entry point, which decodes first, agrees with the
    /// string one.
    #[test]
    fn bytes_and_strings_agree((doc, _) in documents()) {
        prop_assert_eq!(
            format!("{:?}", parse(&doc)),
            format!("{:?}", parse_bytes(doc.as_bytes()))
        );
    }
}

/// Nesting past the depth limit fails with the same error, at the same
/// offset, whatever the line endings and characters around it.
#[test]
fn deep_nesting_fails_alike_with_any_line_endings() {
    for (open, close) in
        [("<a>", "</a>"), ("<é>\r\n", "</é>\r"), ("<a>\r", "</a>")]
    {
        let doc = format!("{}x{}", open.repeat(5_000), close.repeat(5_000));
        let normalized = reference_normalize(&doc, false);
        let raw = parse(&doc).expect_err("too deep");
        assert_eq!(raw.kind, ErrorKind::DepthLimitExceeded);
        assert_eq!(
            format!("{raw:?}"),
            format!("{:?}", parse(&normalized).expect_err("too deep"))
        );
        assert_eq!(events(&doc), events(&normalized));
    }
}

/// Bytes that are not UTF-8 are refused by the decoder before any pass
/// over the text, at the offending byte.
#[test]
fn invalid_utf8_is_refused_at_the_offending_byte() {
    let mut doc = b"<a>\r\nok \xC3".to_vec();
    doc.extend_from_slice(b"\xFF</a>");
    let e = parse_bytes(&doc).expect_err("not UTF-8");
    assert_eq!(e.offset, 8, "{e:?}");
    #[cfg(feature = "std")]
    {
        let failed = match Reader::from_reader(&doc[..]) {
            Err(_) => true,
            Ok(mut reader) => loop {
                match reader.next_event() {
                    Err(_) => break true,
                    Ok(None) => break false,
                    Ok(Some(_)) => {}
                }
            },
        };
        assert!(failed, "the reader refuses it too");
    }
}
