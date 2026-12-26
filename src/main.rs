// SPDX-License-Identifier: MIT
use std::io::{self, Read, Write};
use std::process::ExitCode;
use toc::{mark, parse, strip, ScriptDeclarations, SPEC_VERSION};

const HELP: &str = "TOC reference CLI — mark, validate and strip explicitly TOC-enabled UTF-8 text.

Usage:
  toc mark --tag TAG [--script-map CODE=NAME] [--file PATH | TEXT]
  toc validate [--script-map CODE=NAME] [--file PATH | TEXT]
  toc strip [--script-map CODE=NAME] [--file PATH | TEXT]

TAG: ASCII language or language+Script, joined by '-' for multiple descriptors.
     Examples: en, sa+Deva, es-sa+Deva, sa+Latn-sa+Deva.
--script-map may be repeated for private ISO 15924 codes (Qaaa–Qabx).
If neither --file nor TEXT is supplied, read stdin. Use -- before text starting
with a dash. Input is never rewritten; mark and strip emit exact UTF-8 without
an added newline. Validate is silent on success.
Exit codes: 0 success, 1 invalid TOC, 2 usage or I/O error.
";

enum Failure {
    Usage(String),
    Invalid(toc::TocError),
    Io(io::Error),
}

impl From<toc::TocError> for Failure {
    fn from(value: toc::TocError) -> Self {
        Self::Invalid(value)
    }
}

impl From<io::Error> for Failure {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

fn read_input(file: Option<String>, text: Option<String>) -> Result<String, Failure> {
    match (file, text) {
        (Some(_), Some(_)) => Err(Failure::Usage("use either --file or TEXT, not both".into())),
        (Some(path), None) => Ok(std::fs::read_to_string(path)?),
        (None, Some(text)) => Ok(text),
        (None, None) => {
            let mut text = String::new();
            io::stdin().read_to_string(&mut text)?;
            Ok(text)
        }
    }
}

fn run() -> Result<(), Failure> {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| Failure::Usage("arguments must be valid UTF-8".into()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut args = args.into_iter();
    let Some(command) = args.next() else {
        return Err(Failure::Usage("missing command".into()));
    };
    if command == "--help" || command == "-h" || command == "help" {
        print!("{HELP}");
        return Ok(());
    }
    if command == "--version" || command == "-V" {
        println!(
            "toc {} (TOC specification {SPEC_VERSION})",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }
    if !matches!(command.as_str(), "mark" | "validate" | "strip") {
        return Err(Failure::Usage(format!("unknown command '{command}'")));
    }

    let mut tag = None;
    let mut file = None;
    let mut text = None;
    let mut literals = false;
    let mut declarations = ScriptDeclarations::default();
    while let Some(arg) = args.next() {
        if !literals {
            match arg.as_str() {
                "--help" | "-h" => {
                    print!("{HELP}");
                    return Ok(());
                }
                "--" => {
                    literals = true;
                    continue;
                }
                "--tag" => {
                    if command != "mark" || tag.is_some() {
                        return Err(Failure::Usage(
                            "--tag is required once for mark only".into(),
                        ));
                    }
                    tag = Some(
                        args.next()
                            .ok_or_else(|| Failure::Usage("missing --tag value".into()))?,
                    );
                    continue;
                }
                "--file" => {
                    if file.is_some() {
                        return Err(Failure::Usage("duplicate --file".into()));
                    }
                    file = Some(
                        args.next()
                            .ok_or_else(|| Failure::Usage("missing --file path".into()))?,
                    );
                    continue;
                }
                "--script-map" => {
                    let value = args
                        .next()
                        .ok_or_else(|| Failure::Usage("missing --script-map CODE=NAME".into()))?;
                    let (code, name) = value
                        .split_once('=')
                        .ok_or_else(|| Failure::Usage("expected --script-map CODE=NAME".into()))?;
                    declarations
                        .declare(code, name)
                        .map_err(|e| Failure::Usage(e.to_string()))?;
                    continue;
                }
                _ if arg.starts_with('-') => {
                    return Err(Failure::Usage(format!(
                        "unknown option '{arg}' (use -- before literal text)"
                    )))
                }
                _ => {}
            }
        }
        if text.replace(arg).is_some() {
            return Err(Failure::Usage(
                "pass one quoted TEXT argument or use stdin".into(),
            ));
        }
    }
    if command == "mark" && tag.is_none() {
        return Err(Failure::Usage("mark requires --tag TAG".into()));
    }
    let input = read_input(file, text)?;
    let output = match command.as_str() {
        "mark" => Some(mark(
            tag.as_deref().expect("checked tag"),
            &input,
            &declarations,
        )?),
        "validate" => {
            parse(&input, &declarations)?;
            None
        }
        "strip" => Some(strip(&input, &declarations)?),
        _ => unreachable!(),
    };
    if let Some(output) = output {
        io::stdout().lock().write_all(output.as_bytes())?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Invalid(error)) => {
            eprintln!("toc: {error}");
            ExitCode::from(1)
        }
        Err(Failure::Usage(error)) => {
            eprintln!("toc: {error}\nRun toc --help for usage.");
            ExitCode::from(2)
        }
        Err(Failure::Io(error)) => {
            eprintln!("toc: {error}");
            ExitCode::from(2)
        }
    }
}
