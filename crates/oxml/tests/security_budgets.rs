// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 oxml. All rights reserved.

//! Regression tests for resource accounting at parser boundaries.

use std::fmt::Write as _;

use oxml::{ErrorKind, Limits, parse_with};

#[test]
fn dtd_groups_do_not_exhaust_the_stack() {
    const CHILD: &str = "OXML_DTD_STACK_PROBE";
    if std::env::var_os(CHILD).is_some() {
        let input = format!(
            "<!DOCTYPE a [<!ELEMENT a {}b{}>]><a/>",
            "(".repeat(30_000),
            ")".repeat(30_000)
        );
        assert!(parse_with(&input, Limits::strict()).is_err());
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "dtd_groups_do_not_exhaust_the_stack"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "DTD nesting must return an error: {}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn node_budget_covers_prolog_and_epilog() {
    let mut limits = Limits::strict();
    limits.max_nodes = Some(4);
    for input in [
        format!("{}<a/>", "<!--x-->".repeat(10)),
        format!("<a/>{}", "<?p x?>".repeat(10)),
    ] {
        assert_eq!(
            parse_with(&input, limits).unwrap_err().kind,
            ErrorKind::TooManyNodes
        );
    }
}

#[test]
fn node_budget_covers_self_closing_attributes() {
    let mut limits = Limits::strict();
    limits.max_nodes = Some(4);
    assert_eq!(
        parse_with("<a x='1' y='2' z='3'/>", limits)
            .unwrap_err()
            .kind,
        ErrorKind::TooManyNodes
    );
}

#[test]
fn complete_stream_constructs_are_bounded() {
    let mut limits = Limits::strict();
    limits.max_construct_bytes = Some(16);
    let mut core = oxml::stream::Core::with_limits(limits);
    core.feed(b"<root><a/>").unwrap();
    let mut events = 0;
    while core.next_event().unwrap().is_some() {
        events += 1;
    }
    assert_eq!(events, 3);
    let input = format!("<!--{}-->", "x".repeat(1000));
    assert_eq!(
        core.feed(input.as_bytes()).unwrap_err().kind,
        ErrorKind::ConstructTooLarge
    );
}

#[test]
fn source_and_decoded_bytes_are_separate_budgets() {
    let input = "<a>éé</a>";
    let mut limits = Limits::default();
    limits.max_input_bytes = Some(input.len() - 1);
    assert!(parse_with(input, limits).is_err());
    limits.max_input_bytes = Some(input.len());
    assert!(parse_with(input, limits).is_ok());
    limits.max_document_bytes = Some(input.len() - 1);
    assert!(parse_with(input, limits).is_err());
}

#[cfg(feature = "std")]
#[test]
fn stream_cap_measures_constructs_not_source_chunks() {
    let mut limits = Limits::default();
    limits.max_construct_bytes = Some(16);
    let input = format!("<r>{}</r>", "<a/>".repeat(100));
    let reader =
        oxml::stream::Reader::from_reader_with(input.as_bytes(), limits)
            .unwrap();
    assert_eq!(reader.collect::<oxml::Result<Vec<_>>>().unwrap().len(), 202);
}

#[test]
fn stream_cap_covers_later_constructs_after_eof() {
    let mut limits = Limits::default();
    limits.max_construct_bytes = Some(16);
    let mut core = oxml::stream::Core::with_limits(limits);
    core.feed(b"<r><a/>").unwrap();
    while core.next_event().unwrap().is_some() {}
    let input = format!("<b/><!--{}--></r>", "x".repeat(100));
    core.feed(input.as_bytes()).unwrap();
    core.feed_eof().unwrap();
    assert!(core.next_event().unwrap().is_some());
    assert!(core.next_event().unwrap().is_some());
    assert_eq!(
        core.next_event().unwrap_err().kind,
        ErrorKind::ConstructTooLarge
    );
}

#[test]
fn decoded_byte_budget_covers_transcoding() {
    let input = "<?xml version='1.0' encoding='iso-8859-1'?><a>éé</a>";
    let bytes: Vec<_> = input.chars().map(|c| c as u8).collect();
    let mut limits = Limits::default();
    limits.max_input_bytes = Some(bytes.len());
    limits.max_document_bytes = Some(input.len() - 1);
    assert!(oxml::parse_bytes_with(&bytes, limits).is_err());
    limits.max_document_bytes = Some(input.len());
    assert!(oxml::parse_bytes_with(&bytes, limits).is_ok());
}

#[cfg(feature = "xpath")]
#[test]
fn xpath_arguments_and_literals_have_independent_budgets() {
    let mut limits = Limits::default();
    limits.max_xpath_arguments = 2;
    assert!(
        oxml::XPath::compile_with_limits("concat('a','b','c')", &limits)
            .is_err()
    );
    limits.max_xpath_arguments = 3;
    assert!(
        oxml::XPath::compile_with_limits("concat('a','b','c')", &limits)
            .is_ok()
    );
    limits.max_xpath_nodes = 2;
    assert!(
        oxml::XPath::compile_with_limits("concat('a','b')", &limits).is_err()
    );
    limits.max_xpath_bytes = Some(4);
    assert!(oxml::XPath::compile_with_limits("'abcd'", &limits).is_err());
}

#[cfg(feature = "xpath")]
#[test]
fn xpath_evaluation_stops_at_its_work_budget() {
    use oxml::xpath::{EvalContext, EvalLimits};
    let doc = oxml::parse(&format!("<r>{}</r>", "<a/>".repeat(100))).unwrap();
    let xp = oxml::XPath::compile("//a[following::a]").unwrap();
    let mut limits = EvalLimits::default();
    limits.max_work = 10_000;
    let context = EvalContext::new().with_limits(limits);
    assert!(
        oxml::XPath::compile("true()")
            .unwrap()
            .evaluate_with(&doc, &context)
            .is_ok()
    );
    assert!(xp.evaluate_with(&doc, &context).is_err());
    assert_eq!(xp.evaluate(&doc).nodes().unwrap().len(), 99);
}

#[cfg(feature = "xpath")]
#[test]
fn xpath_evaluation_bounds_materialized_strings() {
    use oxml::xpath::{EvalContext, EvalLimits};
    let doc = oxml::parse("<r>abcdef</r>").unwrap();
    let xp = oxml::XPath::compile("string(/r)").unwrap();
    let mut limits = EvalLimits::default();
    limits.max_string_bytes = 5;
    let context = EvalContext::new().with_limits(limits);
    assert!(xp.evaluate_with(&doc, &context).is_err());
}

#[test]
fn tree_and_stream_charge_the_same_node_reservations() {
    for source in [
        "<!--x--><a/><?p x?>",
        "<a x='1' xmlns:p='u'/>",
        "<a>x<b/></a>",
        "<a><![CDATA[]]><b/></a>",
        "<a> &amp; </a>",
    ] {
        for max in 0..8 {
            let mut limits = Limits::default();
            limits.max_nodes = Some(max);
            let tree = parse_with(source, limits);
            let stream = oxml::stream::Reader::with_limits(source, limits)
                .and_then(Iterator::collect::<oxml::Result<Vec<_>>>);
            assert_eq!(
                tree.as_ref().err(),
                stream.as_ref().err(),
                "{source}: {max}"
            );
            if let Ok(tree) = tree {
                assert!(tree.len() <= max);
            }
        }
    }
}

#[test]
fn dtd_groups_and_conditional_sections_have_their_own_depth_budget() {
    let mut limits = Limits::default();
    limits.max_dtd_depth = 0;
    for model in ["(a)", "(#PCDATA)", "(#PCDATA|a)*"] {
        let source = format!("<!DOCTYPE r [<!ELEMENT r {model}>]><r/>");
        assert_eq!(
            parse_with(&source, limits).unwrap_err().kind,
            ErrorKind::DtdDepthLimitExceeded
        );
    }
    limits.max_dtd_depth = 2;
    assert!(
        parse_with("<!DOCTYPE r [<!ELEMENT r ((a))>]><r/>", limits).is_ok()
    );
    let too_deep = "<!DOCTYPE r [<!ELEMENT r (((a)))>]><r/>";
    assert_eq!(
        parse_with(too_deep, limits).unwrap_err().kind,
        ErrorKind::DtdDepthLimitExceeded
    );
    let subset = format!(
        "{}<!ELEMENT r EMPTY>{}",
        "<![INCLUDE[".repeat(3),
        "]]>".repeat(3)
    );
    let parts: &[(&str, &str)] = &[("parts.dtd", &subset)];
    let error = oxml::parse_with_external(
        "<!DOCTYPE r SYSTEM 'parts.dtd'><r/>",
        limits,
        &parts,
    )
    .unwrap_err();
    assert_eq!(error.kind, ErrorKind::DtdDepthLimitExceeded);
}

#[test]
fn utf16_transcoding_refuses_a_decoded_byte_overrun() {
    let text = "<r>界界</r>";
    let bytes: Vec<_> = [0xff, 0xfe]
        .into_iter()
        .chain(text.encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    let mut limits = Limits::default();
    limits.max_document_bytes = Some(text.len() - 1);
    assert_eq!(
        oxml::parse_bytes_with(&bytes, limits).unwrap_err().kind,
        ErrorKind::DocumentTooLarge
    );
    limits.max_document_bytes = Some(text.len());
    assert!(oxml::parse_bytes_with(&bytes, limits).is_ok());
}

#[test]
fn incremental_source_bytes_are_charged_across_feeds() {
    let mut limits = Limits::default();
    limits.max_input_bytes = Some(10);
    let mut core = oxml::stream::Core::with_limits(limits);
    core.feed(b"<r><a/>").unwrap();
    while core.next_event().unwrap().is_some() {}
    assert_eq!(
        core.feed(b"</r>").unwrap_err().kind,
        ErrorKind::InputTooLarge
    );
}

#[cfg(feature = "std")]
#[test]
fn decoded_budget_is_charged_before_line_ending_normalization() {
    let text = "<?xml version='1.1'?><r>\r\n\u{2028}</r>";
    let utf16: Vec<_> = [0xff, 0xfe]
        .into_iter()
        .chain(text.encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    let mut limits = Limits::default();
    for bytes in [text.as_bytes(), utf16.as_slice()] {
        limits.max_document_bytes = Some(text.len() - 1);
        assert_eq!(
            oxml::parse_bytes_with(bytes, limits).unwrap_err().kind,
            ErrorKind::DocumentTooLarge
        );
        for chunk in [1, 3, bytes.len()] {
            let source = std::io::BufReader::with_capacity(chunk, bytes);
            let stream = oxml::stream::Reader::from_reader_with(source, limits)
                .and_then(Iterator::collect::<oxml::Result<Vec<_>>>);
            assert_eq!(stream.unwrap_err().kind, ErrorKind::DocumentTooLarge);
        }
        limits.max_document_bytes = Some(text.len());
        let stream = oxml::stream::Reader::from_reader_with(bytes, limits)
            .and_then(Iterator::collect::<oxml::Result<Vec<_>>>);
        assert!(stream.is_ok());
    }
}

#[cfg(feature = "xpath")]
#[test]
fn bounded_xpath_preserves_answers_and_resets_per_evaluation() {
    use oxml::xpath::{EvalContext, EvalLimits, Value};
    let doc = oxml::parse("<!DOCTYPE r [<!ATTLIST a id ID #IMPLIED>]><r xml:lang='en'><a id='one'>2</a><b>3</b><a>4</a></r>").unwrap();
    let context = EvalContext::new().with_limits(EvalLimits::default()).bind(
        oxml::ExpandedName::local("x"),
        Value::String("hello".into()),
    );
    for source in [
        "/r/a | /r/b",
        "/r/a/preceding::*",
        "/r/a/following::*",
        "/r/namespace::*",
        "string(/r)",
        "sum(/r/a)",
        "name(/r)",
        "normalize-space(' a  b ')",
        "translate('aaé','aé','界x')",
        "substring('abcdef',2,3)",
        "substring-before('abc','b')",
        "substring-after('abc','b')",
        "concat('a','b')",
        "number(/r/b)",
        "/r/a = /r/b",
        "/r/a != '8'",
        "/r/a < /r/b",
        "/r/a[lang('en')]",
        "id('one')",
        "id(/r/a/@id)",
        "$x",
        "string-length($x)",
    ] {
        let query = oxml::XPath::compile(source).unwrap();
        let expected = query
            .evaluate_with(
                &doc,
                &EvalContext::new().bind(
                    oxml::ExpandedName::local("x"),
                    Value::String("hello".into()),
                ),
            )
            .unwrap();
        assert_eq!(
            query.evaluate_with(&doc, &context).unwrap(),
            expected,
            "{source}"
        );
        assert_eq!(
            query.evaluate_with(&doc, &context).unwrap(),
            expected,
            "fresh budget: {source}"
        );
    }
}

#[cfg(feature = "xpath")]
#[test]
fn bounded_xpath_rejects_large_or_stale_variable_sets_before_copying() {
    use oxml::xpath::{EvalContext, EvalError, EvalLimits, Value};
    let mut doc = oxml::parse("<r><a/></r>").unwrap();
    let mut limits = EvalLimits::default();
    limits.max_nodes = 4;
    let query = oxml::XPath::compile("$nodes").unwrap();
    let context = EvalContext::new().with_limits(limits).bind(
        oxml::ExpandedName::local("nodes"),
        Value::NodeSet(vec![doc.root(); 5]),
    );
    assert_eq!(
        query.evaluate_with(&doc, &context),
        Err(EvalError::LimitExceeded("nodes"))
    );
    let node = doc.children(doc.root_element().unwrap())[0];
    doc.remove(node).unwrap();
    let context = EvalContext::new().with_limits(limits).bind(
        oxml::ExpandedName::local("nodes"),
        Value::NodeSet(vec![node]),
    );
    assert_eq!(query.evaluate_with(&doc, &context), Err(EvalError::Stale));
}

#[cfg(feature = "xpath")]
#[test]
fn name_function_budgets_include_namespace_prefixes_and_pi_targets() {
    use oxml::xpath::{EvalContext, EvalError, EvalLimits};
    let mut doc = oxml::Document::empty();
    let root = doc.append_element(doc.root(), None, "r").unwrap();
    let long = "p".repeat(64);
    let _ = doc.declare_namespace(root, Some(&long), "urn:u").unwrap();
    let _ = doc.append_pi(root, &long, "").unwrap();
    let mut limits = EvalLimits::default();
    limits.max_string_bytes = 5;
    let context = EvalContext::new().with_limits(limits);
    for source in ["name(/r/namespace::*)", "name(//processing-instruction())"]
    {
        let query = oxml::XPath::compile(source).unwrap();
        assert_eq!(query.evaluate(&doc).to_str(&doc), long);
        assert_eq!(
            query.evaluate_with(&doc, &context),
            Err(EvalError::LimitExceeded("string bytes"))
        );
    }
}

/// A DTD whose `<!ATTLIST>` default refers to entity `e{levels}`,
/// where `e{k}` refers to `e{k-1}` `fan` times.
fn attlist_entity_chain(levels: usize, fan: usize) -> String {
    let mut input = String::from("<!DOCTYPE r [<!ENTITY e0 \"x\">");
    for k in 1..=levels {
        let refs = format!("&e{};", k - 1).repeat(fan);
        let _ = write!(input, "<!ENTITY e{k} \"{refs}\">");
    }
    let _ = write!(input, "<!ATTLIST r a CDATA \"&e{levels};\">]><r/>");
    input
}

fn parse_and_stream(input: &str) -> [Result<(), ErrorKind>; 2] {
    let tree = oxml::parse(input).map(|_| ()).map_err(|e| e.kind);
    let stream = (|| {
        let mut reader = oxml::stream::Reader::new(input)?;
        while reader.next_event()?.is_some() {}
        Ok::<(), oxml::Error>(())
    })()
    .map_err(|e| e.kind);
    [tree, stream]
}

#[test]
fn attlist_default_entity_chains_do_not_exhaust_the_stack() {
    const CHILD: &str = "OXML_ATTLIST_CHAIN_PROBE";
    if std::env::var_os(CHILD).is_some() {
        // 80,000 links, about 2 MB: under the default DTD size limit.
        let input = attlist_entity_chain(80_000, 1);
        for result in parse_and_stream(&input) {
            assert_eq!(result, Err(ErrorKind::EntityLimitExceeded));
        }
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "attlist_default_entity_chains_do_not_exhaust_the_stack",
        ])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "a deep entity chain in a default must return an error: {}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn attlist_default_entity_fan_out_is_checked_once_per_entity() {
    // Each level doubles the references. Checked naively this is
    // 2^levels walks; checked once per entity it is linear.
    let (done, wait) = std::sync::mpsc::channel();
    let _worker = std::thread::spawn(move || {
        // e9 down to e0 is ten nested entities, the default
        // `max_entity_depth`; content allows the same and no more.
        let at_limit = attlist_entity_chain(9, 2);
        let past_limit = attlist_entity_chain(40, 2);
        let _ = done
            .send((parse_and_stream(&at_limit), parse_and_stream(&past_limit)));
    });
    let (at_limit, past_limit) = wait
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("checking a default must take linear time in the DTD");
    assert_eq!(at_limit, [Ok(()), Ok(())]);
    assert_eq!(
        past_limit,
        [
            Err(ErrorKind::EntityLimitExceeded),
            Err(ErrorKind::EntityLimitExceeded)
        ]
    );
}

#[test]
fn attlist_default_wide_entity_graph_is_checked_once_per_entity() {
    // Depth stays within the limit, but every entity refers to every
    // earlier one: without memoisation the walk is exponential in the
    // number of entities even at depth 10.
    let (done, wait) = std::sync::mpsc::channel();
    let _worker = std::thread::spawn(move || {
        let mut input = String::from("<!DOCTYPE r [<!ENTITY e0 \"x\">");
        for k in 1..=9 {
            let mut refs = String::new();
            for j in 0..k {
                let _ = write!(refs, "&e{j};");
            }
            let refs = refs.repeat(8);
            let _ = write!(input, "<!ENTITY e{k} \"{refs}\">");
        }
        input.push_str("<!ATTLIST r a CDATA \"&e9;\">]><r/>");
        let _ = done.send(parse_and_stream(&input)[0].clone());
    });
    let tree = wait
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("checking a default must take linear time in the DTD");
    // Declaring the default is fine; using it would hit the expansion
    // budget, which is the content parser's business, not this check's.
    assert!(
        tree.is_ok() || tree == Err(ErrorKind::EntityLimitExceeded),
        "{tree:?}"
    );
}

#[test]
fn entity_expansion_is_linear_in_the_replacement_text() {
    // An entity made of many references and no CDATA section: looking
    // for the next `<![CDATA[` across the whole remaining text at each
    // `&` made one expansion quadratic in its length.
    let (done, wait) = std::sync::mpsc::channel();
    let _worker = std::thread::spawn(move || {
        let value = "&amp;".repeat(160_000);
        let input =
            format!("<!DOCTYPE r [<!ENTITY e \"{value}\">]><r>&e;&e;</r>");
        let _ = done.send(parse_and_stream(&input));
    });
    let results = wait
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("expanding an entity must take linear time in its text");
    assert_eq!(results, [Ok(()), Ok(())]);
}

const DEEP_CHAIN_PROBE: &str = "OXML_DEEP_SERIALISE_PROBE";

#[test]
fn serialising_a_deep_built_tree_does_not_exhaust_the_stack() {
    // The parser bounds depth, but the mutation API does not: writing
    // a tree recursively once per level aborted the process on a long
    // enough chain. Run in a child so an overflow fails this test
    // instead of killing the harness.
    if std::env::var_os(DEEP_CHAIN_PROBE).is_some() {
        let mut doc = oxml::Document::empty();
        let mut at = doc.append_element(doc.root(), None, "r").unwrap();
        for _ in 0..200_000 {
            at = doc.append_element(at, None, "a").unwrap();
        }
        let _ = doc.append_text(at, "x").unwrap();
        let flat = doc.to_xml();
        assert!(
            flat.starts_with("<r><a><a>") && flat.ends_with("</a></a></r>")
        );
        assert_eq!(flat.len(), "<r></r>".len() + 200_000 * "<a></a>".len() + 1);
        let mut sink = String::new();
        doc.write_xml(&mut sink).unwrap();
        assert_eq!(sink, flat);
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "serialising_a_deep_built_tree_does_not_exhaust_the_stack",
        ])
        .env(DEEP_CHAIN_PROBE, "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "serialising must not overflow: {}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn stream_duplicate_attribute_check_is_not_quadratic() {
    // The tree parser moved wide elements to a set for RUSTSEC-2026-0194;
    // the streaming reader still compared each attribute with every
    // earlier one.
    let (done, wait) = std::sync::mpsc::channel();
    let _worker = std::thread::spawn(move || {
        let attrs: String = (0..16_000).fold(String::new(), |mut s, i| {
            let _ = write!(s, " a{i}=''");
            s
        });
        let input = format!("<r>{}</r>", format!("<x{attrs}/>").repeat(20));
        let mut reader =
            oxml::stream::Reader::with_limits(&input, Limits::permissive())
                .unwrap();
        let mut events = 0;
        while reader.next_event().unwrap().is_some() {
            events += 1;
        }
        let duplicate = format!("<r a='1'{attrs} a='2'/>");
        let mut reader =
            oxml::stream::Reader::with_limits(&duplicate, Limits::permissive())
                .unwrap();
        let refused = reader.next_event().map(|_| ()).map_err(|e| e.kind);
        let _ = done.send((events, refused));
    });
    let (events, refused) = wait
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("checking attributes must not take quadratic time");
    assert_eq!(events, 42);
    assert_eq!(refused, Err(ErrorKind::DuplicateAttribute("a".to_owned())));
}

#[test]
fn attlist_default_check_does_not_recurse_whatever_the_depth_limit() {
    // A caller may raise `max_entity_depth` far past the default. The
    // check must then cost heap, not call stack: an 80,000-link chain
    // on a 256 KiB thread used to overflow it. Run in a child so an
    // overflow fails this test instead of killing the harness.
    const CHILD: &str = "OXML_ATTLIST_DEPTH_PROBE";
    if std::env::var_os(CHILD).is_some() {
        let worker = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(|| {
                let mut limits = Limits::default();
                limits.max_entity_depth = 1_000_000;
                parse_with(&attlist_entity_chain(80_000, 1), limits)
                    .map(|_| ())
                    .map_err(|e| e.kind)
            })
            .unwrap();
        let result = worker.join().unwrap();
        assert!(
            result.is_ok() || result == Err(ErrorKind::EntityLimitExceeded),
            "{result:?}"
        );
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "attlist_default_check_does_not_recurse_whatever_the_depth_limit",
        ])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "the check must not overflow: {}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn entity_budget_charges_each_expanded_character_once() {
    // 1,000 characters reached through eight levels of entities cost
    // 1,000 of the budget. Charging every level, and the check of each
    // entity again, made this need more than five times that.
    let leaf = "x".repeat(1_000);
    let mut input = format!("<!DOCTYPE r [<!ENTITY e0 \"{leaf}\">");
    for k in 1..=8 {
        let _ = write!(input, "<!ENTITY e{k} \"&e{};\">", k - 1);
    }
    input.push_str("]><r>&e8;</r>");
    let with_budget = |budget: usize| {
        let mut limits = Limits::default();
        limits.max_entity_expansion = budget;
        parse_with(&input, limits).map(|_| ()).map_err(|e| e.kind)
    };
    assert_eq!(with_budget(1_000), Ok(()));
    assert_eq!(with_budget(999), Err(ErrorKind::EntityLimitExceeded));
}

#[test]
fn limit_errors_inside_parameter_entity_declarations_are_reported() {
    // An ATTLIST default nested past `max_entity_depth` is refused when
    // written directly, or through a parameter entity in the internal
    // subset.
    let mut input = String::from("<!DOCTYPE r [<!ENTITY e0 \"x\">");
    for k in 1..=12 {
        let _ = write!(input, "<!ENTITY e{k} \"&e{};\">", k - 1);
    }
    let direct = format!("{input}<!ATTLIST r a CDATA \"&e12;\">]><r/>");
    let via_pe = format!(
        "{input}<!ENTITY % d '<!ATTLIST r a CDATA \"&e12;\">'>%d;]><r/>"
    );
    for doc in [direct, via_pe] {
        assert_eq!(
            parse_and_stream(&doc),
            [
                Err(ErrorKind::EntityLimitExceeded),
                Err(ErrorKind::EntityLimitExceeded)
            ],
            "{doc}"
        );
    }
}

#[test]
fn limit_errors_in_external_declarations_built_from_parameter_entities() {
    // In the external subset a declaration may hold a parameter-entity
    // reference. Such a declaration that failed to parse only marked
    // the DTD incomplete, which is right for one that cannot be
    // resolved but dropped a limit error too, so the document was
    // accepted.
    let mut dtd = String::from("<!ENTITY e0 \"x\">");
    for k in 1..=12 {
        let _ = write!(dtd, "<!ENTITY e{k} \"&e{};\">", k - 1);
    }
    dtd.push_str("<!ENTITY % v '\"&e12;\"'><!ATTLIST r a CDATA %v;>");
    let source = [("ext.dtd", dtd.as_str())];
    let result = oxml::parse_with_external(
        "<!DOCTYPE r SYSTEM \"ext.dtd\"><r/>",
        Limits::default(),
        &&source[..],
    );
    assert_eq!(
        result.map(|_| ()).map_err(|e| e.kind),
        Err(ErrorKind::EntityLimitExceeded)
    );
}

#[cfg(feature = "xpath")]
#[test]
fn fallible_xpath_entry_points_are_bounded_by_default() {
    use oxml::xpath::{EvalContext, EvalError, EvalLimits, QueryError};
    // n^3 work on 400 elements: seconds unbounded, refused at once with
    // the default budget.
    let doc = oxml::parse(&format!("<r>{}</r>", "<a/>".repeat(400))).unwrap();
    let heavy = "count(//a[//a[//a]])";
    assert!(matches!(
        doc.xpath_one::<f64>(heavy),
        Err(QueryError::LimitExceeded(_))
    ));
    assert!(matches!(
        doc.xpath_all::<String>("//a[//a[//a]]"),
        Err(QueryError::LimitExceeded(_))
    ));
    let compiled = oxml::XPath::compile(heavy).unwrap();
    assert!(matches!(
        compiled.evaluate_with(&doc, &EvalContext::new()),
        Err(EvalError::LimitExceeded(_))
    ));
    // A light query answers as before, and the opt-outs still answer
    // the heavy one.
    assert_eq!(doc.xpath_one::<f64>("count(//a)"), Ok(400.0));
    let mut generous = EvalLimits::default();
    generous.max_work = usize::MAX;
    assert_eq!(
        doc.xpath_one_with::<f64>("count(//a[//a])", generous),
        Ok(400.0)
    );
    assert_eq!(
        oxml::XPath::compile("count(//a[//a])")
            .unwrap()
            .evaluate_with(&doc, &EvalContext::new().unbounded())
            .map(|v| v.to_str(&doc)),
        Ok("400".to_owned())
    );
}
