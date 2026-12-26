// SPDX-License-Identifier: MIT
use toc::{mark, parse, strip, Descriptor, ErrorKind, ScriptDeclarations};

fn ctx() -> ScriptDeclarations {
    ScriptDeclarations::default()
}

#[test]
fn spec_fixtures() {
    // Every row in §9; successful examples assert exact stripping and span count.
    let valid = [
        ("ᵉⁿdeep learning˙", "deep learning", 1),
        (
            "Mi ᶻʰ小猫˙ se llama Paṇḍita.",
            "Mi 小猫 se llama Paṇḍita.",
            1,
        ),
        (
            "🗿 Hoy dije ᶻʰ我想吃早餐˙ y seguí.",
            "🗿 Hoy dije 我想吃早餐 y seguí.",
            1,
        ),
        ("ˢᵃsvātantrya˙.", "svātantrya.", 1),
        (
            "ᵉˢ⁻ˢᵃLa naturaleza de Śiva es cit˙",
            "La naturaleza de Śiva es cit",
            1,
        ),
        ("ᶜᵐⁿ你好˙", "你好", 1),
        ("ᵗʰ⁺ᵗʰᵃⁱสวัสดี˙", "สวัสดี", 1),
        ("ˢᵃ⁺ᵇʳᵃʰ𑀦𑀫𑀃˙", "𑀦𑀫𑀃", 1),
        ("ˢᵃ⁺ˡᵃᵗⁿnamaḥ˙", "namaḥ", 1),
        ("ᶜᵐⁿ⁺ʰᵃⁿᵗ你好˙", "你好", 1),
        ("ᵉˢ⁻ˢᵃ⁺ᵈᵉᵛᵃLa realidad es चित्˙", "La realidad es चित्", 1),
        ("ˢᵃ⁺ˡᵃᵗⁿ⁻ˢᵃ⁺ᵈᵉᵛᵃnamaḥ नमः˙", "namaḥ नमः", 1),
        ("ᵉⁿhello˙ˢᵃnamaḥ˙", "hellonamaḥ", 2),
        (
            "No hay ninguna transición.",
            "No hay ninguna transición.",
            0,
        ),
    ];
    let mut fixture_count = 0;
    for (input, expected, count) in valid {
        assert_eq!(parse(input, &ctx()).unwrap().len(), count, "{input}");
        assert_eq!(strip(input, &ctx()).unwrap(), expected, "{input}");
        fixture_count += 1;
    }
    let invalid = [
        ("ˢᵃ⁺𐞥ᵃᵃᵃsample˙", ErrorKind::UndeclaredPrivateScript),
        ("ᵉⁿ⁺ᵃᵃᵃᵃsample˙", ErrorKind::UnknownScript),
        ("ᵉⁿ˙", ErrorKind::EmptyPayload),
        ("ᵉⁿdeep learning", ErrorKind::UnclosedSpan),
        ("text˙", ErrorKind::OrphanClose),
        ("ᵉⁿ⁻˙", ErrorKind::MalformedOpener),
        ("ᵉⁿ⁺sample˙", ErrorKind::MalformedOpener),
        ("ˢᵃ⁺ᵈᵉᵛनमः˙", ErrorKind::MalformedOpener),
        ("ˢᵃ⁺ᵈᵉᵛᵃ⁺ˡᵃᵗⁿnamaḥ˙", ErrorKind::MalformedOpener),
        ("ˢᵃ⁻ᵈᵉᵛᵃनमः˙", ErrorKind::MalformedOpener),
        ("ᵉⁿthe concept of ˢᵃcit˙˙", ErrorKind::NestedOpener),
    ];
    for (input, expected) in invalid {
        assert_eq!(parse(input, &ctx()).unwrap_err().kind, expected, "{input}");
        assert!(strip(input, &ctx()).is_err(), "{input}");
        fixture_count += 1;
    }
    assert_eq!(fixture_count, 25);
    // Guard against silently dropping or diverging from a specification fixture.
    let section = include_str!("../SPECIFICATION.md")
        .split("## 9. Examples for conformance")
        .nth(1)
        .unwrap()
        .split("## 10.")
        .next()
        .unwrap();
    let documented: Vec<_> = section
        .lines()
        .filter_map(|line| {
            line.strip_prefix("| `")
                .and_then(|line| line.split_once("` |"))
                .map(|(s, _)| s)
        })
        .collect();
    let tested: std::collections::HashSet<_> = valid
        .iter()
        .map(|r| r.0)
        .chain(invalid.iter().map(|r| r.0))
        .collect();
    assert_eq!(documented.len(), 25);
    assert_eq!(
        documented
            .into_iter()
            .collect::<std::collections::HashSet<_>>(),
        tested
    );
}

#[test]
fn descriptors_and_ranges() {
    let text = "🗿 café: ˢᵃ⁺ˡᵃᵗⁿ⁻ˢᵃ⁺ᵈᵉᵛᵃnamaḥ नमः ?˙!";
    let spans = parse(text, &ctx()).unwrap();
    assert_eq!(spans[0].range.start, "🗿 café: ".len());
    assert_eq!(&text[spans[0].payload.clone()], "namaḥ नमः ?");
    assert_eq!(
        spans[0].descriptors,
        [
            Descriptor {
                language: "sa".into(),
                script: Some("latn".into())
            },
            Descriptor {
                language: "sa".into(),
                script: Some("deva".into())
            },
        ]
    );
}

#[test]
fn lossless_round_trip() {
    let payload = "  cafe\u{0301}\r\nनमः ? 🗿\n xᵃ and ü  ";
    for tag in ["en", "sa+Deva", "es-sa+Latn", "sa+Latn-sa+Deva", "txb+Teng"] {
        let marked = mark(tag, payload, &ctx()).unwrap();
        assert_eq!(
            strip(&marked, &ctx()).unwrap().as_bytes(),
            payload.as_bytes()
        );
        let parsed = parse(&marked, &ctx()).unwrap();
        assert_eq!(&marked[parsed[0].payload.clone()], payload);
    }
    assert_eq!(mark("sa+Deva", "नमः", &ctx()).unwrap(), "ˢᵃ⁺ᵈᵉᵛᵃनमः˙");
    assert_eq!(
        mark("es-sa+Deva", "hola नमः", &ctx()).unwrap(),
        "ᵉˢ⁻ˢᵃ⁺ᵈᵉᵛᵃhola नमः˙"
    );
}

#[test]
fn punctuation_is_authored_not_inferred() {
    let question = "So, we have the following question: ˢᵃ⁺ᵈᵉᵛᵃप्रकाशस्य मुख्यं गुणं किं वा चैतन्यम् ?˙";
    let statement = "Did she say ˢᵃ⁺ᵈᵉᵛᵃअहं गच्छामि˙?";
    for (text, payload) in [
        (question, "प्रकाशस्य मुख्यं गुणं किं वा चैतन्यम् ?"),
        (statement, "अहं गच्छामि"),
    ] {
        let parsed = parse(text, &ctx()).unwrap();
        assert_eq!(&text[parsed[0].payload.clone()], payload);
    }
}

#[test]
fn private_registry_and_unknown_codes() {
    let mut local = ctx();
    local.declare("Qaaa", "Tocharian script").unwrap();
    local.declare("Qabx", "Example private script").unwrap();
    assert!(local.declare("Qaby", "not reserved").is_err());
    assert!(local.declare("Latn", "override").is_err());
    assert!(local.declare("Qaaa", "different meaning").is_err());
    let private = "ˢᵃ⁺𐞥ᵃᵃᵃsample˙";
    assert_eq!(strip(private, &local).unwrap(), "sample");
    assert_eq!(
        strip(&mark("txb+Qabx", "sample", &local).unwrap(), &local).unwrap(),
        "sample"
    );
    assert_eq!(
        mark("qq", "sample", &local).unwrap_err().kind,
        ErrorKind::UnknownLanguage
    );
    assert_eq!(
        mark("en+Aaaa", "sample", &local).unwrap_err().kind,
        ErrorKind::UnknownScript
    );
    assert!(mark("sa+Teng", "sample", &ctx()).is_ok()); // Registry is not a glyph/semantic test.
    assert!(mark("sa+Zzzz", "sample", &ctx()).is_ok());
}

#[test]
fn literal_and_invalid_payload_edges() {
    assert_eq!(strip("xᵃ + x⁺", &ctx()).unwrap(), "xᵃ + x⁺");
    for text in [
        "",
        " \t\n",
        "ᵃstarts with marker",
        "literal˙dot",
        "literal ˢᵃ run",
        "⁺literal",
    ] {
        assert!(mark("en", text, &ctx()).is_err(), "{text:?}");
    }
    // Reject the entire document, even when a valid span precedes a malformed one.
    assert!(strip("ᵉⁿgood˙ˢᵃmissing close", &ctx()).is_err());
    assert!(parse("ˢᵃ \t\u{00A0}˙", &ctx()).is_err());
}

#[test]
fn all_snapshot_codes_are_usable() {
    for lang in include_str!("../registry/languages.txt").lines() {
        assert!(mark(lang, "sample", &ctx()).is_ok(), "{lang}");
    }
    for script in include_str!("../registry/scripts.txt").lines() {
        assert!(
            mark(&format!("sa+{script}"), "sample", &ctx()).is_ok(),
            "{script}"
        );
    }
    let mut local = ctx();
    for a in 'a'..='b' {
        for b in 'a'..='z' {
            if (a, b) > ('b', 'x') {
                continue;
            }
            let code = format!("qa{a}{b}");
            local.declare(&code, "fixture local script").unwrap();
            assert!(
                mark(&format!("sa+{code}"), "sample", &local).is_ok(),
                "{code}"
            );
        }
    }
}
