// SPDX-License-Identifier: MIT
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn toc(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_toc"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn cli_pipeline_exact_bytes() {
    let input = "  🗿 cafe\u{0301}\r\nनमः ?\n".as_bytes();
    let marked = toc(&["mark", "--tag", "es-sa+Deva"], input);
    assert!(marked.status.success(), "{:?}", marked);
    let valid = toc(&["validate"], &marked.stdout);
    assert!(valid.status.success());
    assert!(valid.stdout.is_empty());
    let stripped = toc(&["strip"], &marked.stdout);
    assert!(stripped.status.success());
    assert_eq!(stripped.stdout, input);
}

#[test]
fn cli_errors_have_no_partial_stdout() {
    let malformed = "ᵉⁿgood˙ˢᵃunclosed".as_bytes();
    for command in ["validate", "strip"] {
        let result = toc(&[command], malformed);
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8(result.stderr)
            .unwrap()
            .contains("UTF-8 byte"));
    }
    assert_eq!(toc(&["mark"], b"sample").status.code(), Some(2));
    assert_eq!(toc(&["strip"], &[0xff]).status.code(), Some(2));
}

#[test]
fn cli_arguments_and_private_mapping() {
    let result = toc(
        &[
            "mark",
            "--tag",
            "sa+Qaaa",
            "--script-map",
            "Qaaa=Local script",
            "--",
            "-sample",
        ],
        b"",
    );
    assert!(result.status.success());
    assert_eq!(
        String::from_utf8(result.stdout.clone()).unwrap(),
        "ˢᵃ⁺𐞥ᵃᵃᵃ-sample˙"
    );
    assert_eq!(toc(&["validate"], &result.stdout).status.code(), Some(1));
    let stripped = toc(
        &["strip", "--script-map", "Qaaa=Local script"],
        &result.stdout,
    );
    assert!(stripped.status.success());
    assert_eq!(stripped.stdout, b"-sample");
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("registry/README.md");
    // A known UTF-8 file with no TOC marker sequences, except ASCII backticks.
    let expected = std::fs::read(&file).unwrap();
    let output = toc(&["strip", "--file", file.to_str().unwrap()], b"");
    assert!(output.status.success(), "{:?}", output);
    assert_eq!(output.stdout, expected);
    assert_eq!(
        toc(&["strip", "--file", file.to_str().unwrap(), "other"], b"")
            .status
            .code(),
        Some(2)
    );
}
