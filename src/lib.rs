// SPDX-License-Identifier: MIT
//! Lossless syntax operations for TOC 0.2.0, independent of language detection.

use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::ops::Range;
use std::sync::OnceLock;

pub const SPEC_VERSION: &str = "0.2.0";
pub const END: char = '˙';
const MINUS: char = '⁻';
const PLUS: char = '⁺';
const LETTERS: [char; 26] = [
    'ᵃ', 'ᵇ', 'ᶜ', 'ᵈ', 'ᵉ', 'ᶠ', 'ᵍ', 'ʰ', 'ⁱ', 'ʲ', 'ᵏ', 'ˡ', 'ᵐ', 'ⁿ', 'ᵒ', 'ᵖ', '𐞥', 'ʳ', 'ˢ',
    'ᵗ', 'ᵘ', 'ᵛ', 'ʷ', 'ˣ', 'ʸ', 'ᶻ',
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    MalformedOpener,
    UnknownLanguage,
    UnknownScript,
    UndeclaredPrivateScript,
    InvalidDeclaration,
    EmptyPayload,
    UnclosedSpan,
    OrphanClose,
    NestedOpener,
    UnrepresentablePayload,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocError {
    pub kind: ErrorKind,
    /// Byte offset in the UTF-8 input, or None for ASCII tag/declaration errors.
    pub offset: Option<usize>,
    pub detail: String,
}

impl TocError {
    fn new(kind: ErrorKind, offset: Option<usize>, detail: impl Into<String>) -> Self {
        Self {
            kind,
            offset,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for TocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.kind)?;
        if let Some(offset) = self.offset {
            write!(f, " at UTF-8 byte {offset}")?;
        }
        write!(f, ": {}", self.detail)
    }
}

impl std::error::Error for TocError {}

#[derive(Debug, Clone, Default)]
pub struct ScriptDeclarations(BTreeMap<String, String>);

fn is_private_script(code: &str) -> bool {
    code.len() == 4
        && code.bytes().all(|b| b.is_ascii_lowercase())
        && ("qaaa"..="qabx").contains(&code)
}

impl ScriptDeclarations {
    /// Declare a document/corpus-local writing system (Qaaa through Qabx).
    /// Codes are case-insensitive; the meaning must be nonempty and unique.
    pub fn declare(&mut self, code: &str, name: &str) -> Result<(), TocError> {
        let code = code.to_ascii_lowercase();
        if !is_private_script(&code) || name.trim().is_empty() {
            return Err(TocError::new(
                ErrorKind::InvalidDeclaration,
                None,
                "expected a private ISO 15924 code Qaaa–Qabx and a nonempty name",
            ));
        }
        if let Some(previous) = self.0.get(&code) {
            if previous != name {
                return Err(TocError::new(
                    ErrorKind::InvalidDeclaration,
                    None,
                    format!("conflicting declarations for {code}"),
                ));
            }
        } else {
            self.0.insert(code, name.to_owned());
        }
        Ok(())
    }
}

static LANGUAGES: OnceLock<HashSet<&'static str>> = OnceLock::new();
static SCRIPTS: OnceLock<HashSet<&'static str>> = OnceLock::new();

pub fn is_registered_language(code: &str) -> bool {
    LANGUAGES
        .get_or_init(|| include_str!("../registry/languages.txt").lines().collect())
        .contains(code)
}

pub fn is_registered_script(code: &str) -> bool {
    SCRIPTS
        .get_or_init(|| include_str!("../registry/scripts.txt").lines().collect())
        .contains(code)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Descriptor {
    pub language: String,
    pub script: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    /// Full range including opener and closing delimiter (UTF-8 byte offsets).
    pub range: Range<usize>,
    /// Exact payload range, excluding markers (UTF-8 byte offsets).
    pub payload: Range<usize>,
    pub descriptors: Vec<Descriptor>,
}

fn parse_tags(
    tags: &str,
    declarations: &ScriptDeclarations,
    offset: Option<usize>,
) -> Result<Vec<Descriptor>, TocError> {
    let malformed =
        || {
            TocError::new(ErrorKind::MalformedOpener, offset,
        "expected language (2–3 ASCII letters), optionally +script (4 letters), joined with -")
        };
    let mut descriptors = Vec::new();
    // First check the entire production before looking up registry codes.
    for item in tags.split('-') {
        let mut pieces = item.split('+');
        let language = pieces.next().ok_or_else(malformed)?;
        let script = pieces.next();
        if !(2..=3).contains(&language.len())
            || !language.bytes().all(|b| b.is_ascii_lowercase())
            || pieces.next().is_some()
            || script.is_some_and(|s| s.len() != 4 || !s.bytes().all(|b| b.is_ascii_lowercase()))
        {
            return Err(malformed());
        }
        descriptors.push(Descriptor {
            language: language.to_owned(),
            script: script.map(str::to_owned),
        });
    }
    for descriptor in &descriptors {
        if !is_registered_language(&descriptor.language) {
            return Err(TocError::new(
                ErrorKind::UnknownLanguage,
                offset,
                format!(
                    "unregistered primary language code '{}'",
                    descriptor.language
                ),
            ));
        }
        if let Some(script) = &descriptor.script {
            if is_private_script(script) {
                if !declarations.0.contains_key(script) {
                    return Err(TocError::new(
                        ErrorKind::UndeclaredPrivateScript,
                        offset,
                        format!("private script code '{script}' requires a local declaration"),
                    ));
                }
            } else if !is_registered_script(script) {
                return Err(TocError::new(
                    ErrorKind::UnknownScript,
                    offset,
                    format!("unrecognized ISO 15924 code '{script}'"),
                ));
            }
        }
    }
    Ok(descriptors)
}

fn decode(c: char) -> Option<char> {
    match c {
        MINUS => Some('-'),
        PLUS => Some('+'),
        _ => LETTERS
            .iter()
            .position(|&x| x == c)
            .map(|i| (b'a' + i as u8) as char),
    }
}

fn encode(c: char) -> char {
    match c {
        '-' => MINUS,
        '+' => PLUS,
        _ => LETTERS[(c as u8 - b'a') as usize],
    }
}

fn marker_run(input: &str, start: usize) -> (usize, usize) {
    let mut end = start;
    let mut count = 0;
    for c in input[start..].chars().take_while(|&c| decode(c).is_some()) {
        end += c.len_utf8();
        count += 1;
    }
    (end, count)
}

/// Parse an explicitly TOC-enabled plain-text region. Fail at the first error.
/// No guessing, normalization, repair, or mutation of the input occurs.
pub fn parse(input: &str, declarations: &ScriptDeclarations) -> Result<Vec<Span>, TocError> {
    let mut pos = 0;
    let mut spans = Vec::new();
    while pos < input.len() {
        let c = input[pos..].chars().next().expect("character boundary");
        if c == END {
            return Err(TocError::new(
                ErrorKind::OrphanClose,
                Some(pos),
                "closing dot outside a span",
            ));
        }
        if decode(c).is_none() {
            pos += c.len_utf8();
            continue;
        }
        let (opener_end, count) = marker_run(input, pos);
        if count < 2 {
            pos = opener_end;
            continue;
        }
        let ascii: String = input[pos..opener_end]
            .chars()
            .map(|ch| decode(ch).expect("marker"))
            .collect();
        let descriptors = parse_tags(&ascii, declarations, Some(pos))?;
        let start = pos;
        let payload_start = opener_end;
        pos = opener_end;
        let mut non_whitespace = false;
        loop {
            let Some(c) = input[pos..].chars().next() else {
                return Err(TocError::new(
                    ErrorKind::UnclosedSpan,
                    Some(start),
                    "missing closing dot ˙",
                ));
            };
            if c == END {
                if !non_whitespace {
                    return Err(TocError::new(
                        ErrorKind::EmptyPayload,
                        Some(payload_start),
                        "span must contain a non-whitespace character",
                    ));
                }
                let end = pos + c.len_utf8();
                spans.push(Span {
                    range: start..end,
                    payload: payload_start..pos,
                    descriptors,
                });
                pos = end;
                break;
            }
            if decode(c).is_some() {
                let (end, count) = marker_run(input, pos);
                if count >= 2 {
                    return Err(TocError::new(
                        ErrorKind::NestedOpener,
                        Some(pos),
                        "opener-like sequence before closing dot; nesting is not supported",
                    ));
                }
                non_whitespace = true;
                pos = end;
            } else {
                non_whitespace |= !c.is_whitespace();
                pos += c.len_utf8();
            }
        }
    }
    Ok(spans)
}

/// Generate exactly one span with ASCII descriptors such as es-sa+Deva.
/// The payload must be representable within the core (no literal reserved runs).
pub fn mark(
    tags: &str,
    payload: &str,
    declarations: &ScriptDeclarations,
) -> Result<String, TocError> {
    let tags = tags.to_ascii_lowercase();
    parse_tags(&tags, declarations, None)?;
    if payload.trim().is_empty() {
        return Err(TocError::new(
            ErrorKind::EmptyPayload,
            None,
            "span must contain a non-whitespace character",
        ));
    }
    if payload.chars().next().is_some_and(|c| decode(c).is_some()) || payload.contains(END) {
        return Err(TocError::new(
            ErrorKind::UnrepresentablePayload,
            None,
            "payload begins with a marker or contains a reserved closing dot",
        ));
    }
    let opener: String = tags.chars().map(encode).collect();
    let mut output = String::with_capacity(opener.len() + payload.len() + END.len_utf8());
    output.push_str(&opener);
    output.push_str(payload);
    output.push(END);
    let spans = parse(&output, declarations)?;
    if spans.len() != 1 || &output[spans[0].payload.clone()] != payload {
        return Err(TocError::new(
            ErrorKind::UnrepresentablePayload,
            None,
            "payload is not one lossless TOC span",
        ));
    }
    Ok(output)
}

/// Strip only valid TOC annotations. Return an error without partial results.
pub fn strip(input: &str, declarations: &ScriptDeclarations) -> Result<String, TocError> {
    let spans = parse(input, declarations)?;
    let mut output = String::with_capacity(input.len());
    let mut cursor = 0;
    for span in spans {
        output.push_str(&input[cursor..span.range.start]);
        output.push_str(&input[span.payload]);
        cursor = span.range.end;
    }
    output.push_str(&input[cursor..]);
    Ok(output)
}
