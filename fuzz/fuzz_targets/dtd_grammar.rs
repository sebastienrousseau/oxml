// SPDX-FileCopyrightText: 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com>
// SPDX-License-Identifier: Apache-2.0 OR MIT
#![no_main]
//! DTDs built from a small grammar must parse in time proportional to
//! their size.
//!
//! Byte-level fuzzing almost never writes a well-formed internal subset
//! with entities that reference one another, which is why it never
//! reached GHSA-ccjf-58vf-f66c: exponential checking of `<!ATTLIST>`
//! defaults, unbounded recursion on long chains, and quadratic
//! expansion. This target builds DOCTYPEs from structured input --
//! entity chains, fan-out, references in content and in defaults,
//! character references -- so every input exercises that machinery
//! (grammar-based fuzzing, Godefroid, Kiezun and Levin, PLDI 2008).
//!
//! Two oracles: no panic, as everywhere, and a time ceiling. Under
//! `Limits::strict()` the expansion budget is 100,000 characters, so a
//! correct parser finishes any of these inputs in well under the
//! ceiling; one that walks entities exponentially or rescans text per
//! reference does not.

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;

/// Most entities and parts per list, so inputs stay small and a slow
/// parse is the parser's fault, not the input's size.
const MAX_ITEMS: usize = 48;

#[derive(Arbitrary, Debug)]
enum Part {
    /// Literal text of this many `x`.
    Text(u8),
    /// A reference to the entity with this index, wrapping round; it
    /// may point forward or at itself, which must be refused cleanly.
    Ref(u8),
    /// A character reference.
    CharRef(u16),
    /// A predefined entity.
    Amp,
    /// Markup, which content may hold and an attribute value may not.
    Element,
}

#[derive(Arbitrary, Debug)]
struct Grammar {
    entities: Vec<Vec<Part>>,
    defaults: Vec<Vec<Part>>,
    content: Vec<Part>,
}

fn render(parts: &[Part], entities: usize, out: &mut String) {
    for part in parts.iter().take(MAX_ITEMS) {
        match part {
            Part::Text(n) => {
                out.extend(std::iter::repeat_n('x', usize::from(*n)))
            }
            Part::Ref(i) if entities > 0 => {
                let _ = write!(out, "&e{};", usize::from(*i) % entities);
            }
            Part::Ref(_) => out.push_str("&undeclared;"),
            Part::CharRef(c) => {
                let _ = write!(out, "&#{c};");
            }
            Part::Amp => out.push_str("&amp;"),
            Part::Element => out.push_str("<b>y</b>"),
        }
    }
}

impl Grammar {
    fn document(&self) -> String {
        let entities = self.entities.len().min(MAX_ITEMS);
        let mut doc = String::from("<!DOCTYPE r [");
        for (k, parts) in self.entities.iter().take(MAX_ITEMS).enumerate() {
            let _ = write!(doc, "<!ENTITY e{k} \"");
            render(parts, entities, &mut doc);
            doc.push_str("\">");
        }
        for (k, parts) in self.defaults.iter().take(MAX_ITEMS).enumerate() {
            let _ = write!(doc, "<!ATTLIST r a{k} CDATA \"");
            render(parts, entities, &mut doc);
            doc.push_str("\">");
        }
        doc.push_str("]><r>");
        render(&self.content, entities, &mut doc);
        doc.push_str("</r>");
        doc
    }
}

fuzz_target!(|grammar: Grammar| {
    let doc = grammar.document();
    let ceiling = Duration::from_millis(100)
        + Duration::from_millis(1) * (doc.len() / 1024) as u32;

    let started = Instant::now();
    let _ = oxml::parse_with(&doc, oxml::Limits::strict());
    if let Ok(mut reader) =
        oxml::stream::Reader::with_limits(&doc, oxml::Limits::strict())
    {
        while let Ok(Some(_)) = reader.next_event() {}
    }
    let took = started.elapsed();
    assert!(
        took <= ceiling,
        "{} bytes took {took:?}, past the {ceiling:?} ceiling: {doc}",
        doc.len()
    );

    // Under the default limits only the no-panic contract applies: the
    // larger budget makes a slow but bounded parse legitimate.
    let _ = oxml::parse(&doc);
});
