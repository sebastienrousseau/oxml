// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 oxml. All rights reserved.

//! Parser behaviour and well-formedness rules.

use std::fmt::Write as _;

use oxml::{ErrorKind, NodeKind, parse};

#[test]
fn parses_a_minimal_document() {
    let d = parse("<a/>").expect("parses");
    let root = d.root_element().expect("has a root element");
    assert_eq!(d.element_name(root).unwrap().local, "a");
    assert!(d.children(root).is_empty());
}

#[test]
fn merges_adjacent_character_data() {
    // Text, entity, and CDATA in sequence must arrive as one text
    // node — a caller should never have to stitch runs together.
    let d = parse("<a>one &amp; <![CDATA[two]]> three</a>").expect("parses");
    let root = d.root_element().unwrap();
    let kids = d.children(root);
    assert_eq!(kids.len(), 1, "expected a single merged text node");
    assert_eq!(d.text(root), "one & two three");
}

#[test]
fn resolves_the_five_predefined_entities() {
    let d = parse("<a>&lt;&gt;&amp;&apos;&quot;</a>").expect("parses");
    assert_eq!(d.text(d.root_element().unwrap()), "<>&'\"");
}

#[test]
fn resolves_numeric_character_references() {
    let d = parse("<a>&#65;&#x42;</a>").expect("parses");
    assert_eq!(d.text(d.root_element().unwrap()), "AB");
}

/// External and custom entities are never expanded.
/// External entities are never dereferenced, which makes XXE
/// structurally impossible rather than merely mitigated. Internal
/// entities *are* expanded — a conforming parser must, and many valid
/// documents depend on it — but under a per-document budget and a depth
/// cap.
#[test]
fn an_external_entity_is_never_dereferenced() {
    let src = r#"<!DOCTYPE a [<!ENTITY xxe SYSTEM "file:///etc/passwd">]>
                 <a>&xxe;</a>"#;
    let doc = parse(src).expect("declared, so not an error");
    assert_eq!(doc.text(doc.root()).trim(), "");
}

#[test]
fn an_undeclared_entity_is_still_an_error() {
    let src = "<!DOCTYPE a [<!ENTITY known \"x\">]><a>&unknown;</a>";
    let err = parse(src).expect_err("undeclared");
    assert!(matches!(err.kind, ErrorKind::UnknownEntity(_)), "{err:?}");
}

#[test]
fn an_undeclared_entity_is_tolerated_when_the_dtd_is_incomplete() {
    let src = r#"<!DOCTYPE a SYSTEM "a.dtd"><a>&maybe;</a>"#;
    assert!(parse(src).is_ok());
}

#[test]
fn internal_entities_expand() {
    let src = "<!DOCTYPE a [<!ENTITY greet \"hello\">]><a>&greet; world</a>";
    let doc = parse(src).expect("valid");
    assert_eq!(doc.text(doc.root()), "hello world");
}

#[test]
fn billion_laughs_is_rejected_by_the_depth_bound() {
    let mut src = String::from("<!DOCTYPE lolz [<!ENTITY lol \"lol\">");
    for i in 1..=9 {
        let prev = if i == 1 {
            "lol".to_owned()
        } else {
            format!("lol{}", i - 1)
        };
        let _ = write!(
            src,
            "<!ENTITY lol{i} \"{}\">",
            format!("&{prev};").repeat(10)
        );
    }
    src.push_str("]><lolz>&lol9;</lolz>");
    let err = parse(&src).expect_err("must not expand");
    assert!(
        matches!(err.kind, ErrorKind::EntityLimitExceeded),
        "{err:?}"
    );
}

#[test]
fn quadratic_blowup_is_rejected_by_the_document_budget() {
    // One large entity referenced many times at depth one. The depth
    // cap cannot see this; only a per-document budget can. A
    // per-reference budget let it through, yielding 100 MB of text from
    // 100 KB of input.
    let big = "x".repeat(100_000);
    let mut src = format!("<!DOCTYPE q [<!ENTITY big \"{big}\">]><q>");
    for _ in 0..1000 {
        src.push_str("&big;");
    }
    src.push_str("</q>");
    let err = parse(&src).expect_err("must not expand");
    assert!(
        matches!(err.kind, ErrorKind::EntityLimitExceeded),
        "{err:?}"
    );
}

#[test]
fn namespaces_resolve_by_uri_not_prefix() {
    // Different prefixes, same URI: the names must be equal.
    let d = parse(r#"<r xmlns:a="urn:x" xmlns:b="urn:x"><a:e/><b:e/></r>"#)
        .expect("parses");
    let root = d.root_element().unwrap();
    let kids = d.children(root);
    let first = d.element_name(kids[0]).unwrap();
    let second = d.element_name(kids[1]).unwrap();
    assert_eq!(first, second);
    assert_eq!(first.namespace.as_deref(), Some("urn:x"));
}

/// An unprefixed attribute is in *no* namespace, even when its element
/// is in one. Conflating the two is the classic namespace bug.
#[test]
fn default_namespace_applies_to_elements_not_attributes() {
    let d = parse(r#"<r xmlns="urn:d" id="7"/>"#).expect("parses");
    let root = d.root_element().unwrap();
    assert_eq!(
        d.element_name(root).unwrap().namespace.as_deref(),
        Some("urn:d")
    );
    let attrs = d.attributes(root);
    assert_eq!(attrs.len(), 1);
    assert_eq!(d.name(attrs[0].name).expect("interned").namespace, None);
}

#[test]
fn undeclared_prefixes_are_rejected() {
    let err = parse("<a:e/>").expect_err("prefix is not bound");
    assert!(matches!(err.kind, ErrorKind::UnboundPrefix(_)));
}

#[test]
fn the_xml_prefix_is_bound_without_declaration() {
    let d = parse(r#"<a xml:lang="en"/>"#).expect("parses");
    let root = d.root_element().unwrap();
    assert_eq!(
        d.name(d.attributes(root)[0].name)
            .expect("interned")
            .namespace
            .as_deref(),
        Some("http://www.w3.org/XML/1998/namespace")
    );
}

#[test]
fn mismatched_end_tags_are_rejected() {
    let err = parse("<a></b>").expect_err("mismatched");
    assert!(matches!(err.kind, ErrorKind::MismatchedEndTag { .. }));
}

#[test]
fn duplicate_attributes_are_rejected() {
    let err = parse(r#"<a x="1" x="2"/>"#).expect_err("duplicate");
    assert!(matches!(err.kind, ErrorKind::DuplicateAttribute(_)));
}

/// Two prefixes bound to one namespace give two attributes the same
/// expanded name, which Namespaces in XML forbids even though the two
/// are spelled differently.
///
/// Only the W3C suite covered this, so it survived a change that made
/// interned name ids prefix-sensitive: the ids stopped being equal and
/// an id comparison stopped seeing the collision. Names, not ids,
/// decide whether two attributes are the same attribute.
#[test]
fn attributes_colliding_only_after_expansion_are_rejected() {
    let err = parse(r#"<a xmlns:p="urn:u" xmlns:q="urn:u" p:x="1" q:x="2"/>"#)
        .expect_err("same expanded name");
    assert!(
        matches!(err.kind, ErrorKind::DuplicateAttribute(_)),
        "got {:?}",
        err.kind
    );

    // The mirror image must still parse: same local name, genuinely
    // different namespaces.
    assert!(
        parse(r#"<a xmlns:p="urn:u" xmlns:q="urn:v" p:x="1" q:x="2"/>"#)
            .is_ok(),
        "different namespaces are different attributes"
    );

    // An unprefixed attribute is in no namespace even when a default
    // namespace is declared, so it cannot collide with a prefixed one.
    assert!(
        parse(r#"<a xmlns="urn:u" xmlns:p="urn:u" x="1" p:x="2"/>"#).is_ok(),
        "an unprefixed attribute is in no namespace"
    );
}

#[test]
fn content_after_the_root_element_is_rejected() {
    let err = parse("<a/><b/>").expect_err("two roots");
    assert!(matches!(err.kind, ErrorKind::TrailingContent));
}

#[test]
fn a_document_needs_a_root_element() {
    let err = parse("<!-- just a comment -->").expect_err("no root element");
    assert!(matches!(err.kind, ErrorKind::NoRootElement));
}

#[test]
fn comments_and_processing_instructions_are_preserved() {
    let d = parse("<?xml version=\"1.0\"?><a><!--c--><?pi data?></a>")
        .expect("parses");
    let root = d.root_element().unwrap();
    let kids = d.children(root);
    assert!(matches!(d.kind(kids[0]), Some(NodeKind::Comment(c)) if c == "c"));
    assert!(matches!(
        d.kind(kids[1]),
        Some(NodeKind::ProcessingInstruction { target, data })
            if target == "pi" && data == "data"
    ));
}

#[test]
fn a_doctype_with_a_bracketed_subset_does_not_end_early() {
    // The `>` inside the internal subset must not terminate the
    // doctype.
    let d =
        parse("<!DOCTYPE a [<!ELEMENT a (#PCDATA)>]><a>x</a>").expect("parses");
    assert_eq!(d.text(d.root_element().unwrap()), "x");
}

#[test]
fn errors_report_a_usable_line_and_column() {
    let src = "<a>\n  <b>\n</a>";
    let err = parse(src).expect_err("mismatched");
    let (line, col) = err.line_column(src);
    assert!(line >= 2, "line was {line}");
    assert!(col >= 1);
}

#[test]
fn unterminated_constructs_are_rejected_not_hung() {
    for src in [
        "<a>",
        "<a><!-- unterminated",
        "<a attr='unterminated>",
        "<?pi unterminated",
    ] {
        assert!(parse(src).is_err(), "should reject: {src}");
    }
}

/// A name spelled the same way resolves afresh wherever the bindings
/// in scope differ: the parser remembers recently interned names by
/// spelling, and a remembered name must never outlive the bindings it
/// was resolved under.
#[test]
fn a_rebound_prefix_resolves_afresh_in_tree_and_stream() {
    let source = r#"<r><a xmlns:p="u1"><p:x p:y="1"/></a><a xmlns:p="u2"><p:x p:y="2"/></a><a xmlns="d"><x y="3"/></a><a xmlns="d"><b xmlns=""><x/></b></a><x/></r>"#;
    let expected = [
        (Some("u1"), "x"),
        (Some("u2"), "x"),
        (Some("d"), "x"),
        (None, "x"),
        (None, "x"),
    ];

    let doc = oxml::parse(source).expect("well-formed");
    let tree: Vec<_> = doc
        .descendants()
        .filter_map(|id| doc.element_name(id))
        .filter(|n| n.local == "x")
        .map(|n| (n.namespace.clone(), n.local.clone()))
        .collect();

    let mut stream = Vec::new();
    let mut attrs = Vec::new();
    let mut reader = oxml::stream::Reader::new(source).expect("well-formed");
    while let Some(event) = reader.next_event().expect("well-formed") {
        if let oxml::stream::Event::StartElement {
            name, attributes, ..
        } = event
            && name.local == "x"
        {
            stream.push((name.namespace.clone(), name.local.clone()));
            attrs.extend(attributes.into_iter().map(|(n, _)| n.namespace));
        }
    }

    let expected: Vec<_> = expected
        .iter()
        .map(|(ns, l)| (ns.map(str::to_owned), (*l).to_owned()))
        .collect();
    assert_eq!(tree, expected);
    assert_eq!(stream, expected);
    // Prefixed attributes take the prefix's namespace; unprefixed ones
    // none, whatever the default namespace.
    assert_eq!(attrs, [Some("u1".to_owned()), Some("u2".to_owned()), None]);
}
