# Translingual Orthographic Convention (TOC)

**Many languages. One discourse.**

TOC is a plain-text convention for deliberate language switching in written discourse. Compact Unicode superscript descriptors identify languages and optional writing systems; a raised dot closes each marked passage.

- `ᵉⁿdeep learning˙` — English
- `ˢᵃ⁺ᵈᵉᵛᵃनमः˙` — Sanskrit in Devanagari
- `ᵉˢ⁻ˢᵃLa naturaleza de Śiva es cit˙` — Spanish and Sanskrit

Read the [TOC 0.2.0 draft specification](SPECIFICATION.md) for the notation, Unicode encoding, grammar, and conformance examples.

## Status

TOC 0.2.0 is a draft orthographic specification usable manually. The Rust reference CLI implements its core syntax. Input methods and automatic language annotation (Auto TOC) remain planned.

## Reference CLI

Build locally with a stable Rust toolchain (Rust 1.70 or newer). No third-party crate, model, network request, or system-wide input method is needed.

```sh
cargo build --release --offline
cargo test --offline
```

The binary is `target/release/toc`. Run `cargo install --path . --offline` if you want it in your Cargo binary directory.

```sh
toc mark --tag sa+Deva 'नमः'
# ˢᵃ⁺ᵈᵉᵛᵃनमः˙

toc mark --tag es-sa+Deva 'La realidad es चित्'
# ᵉˢ⁻ˢᵃ⁺ᵈᵉᵛᵃLa realidad es चित्˙

printf '%s' 'ᵉⁿdeep learning˙' | toc validate
printf '%s' 'ᵉⁿdeep learning˙' | toc strip
# deep learning
```

Use `--file PATH`, a single quoted text argument, or stdin. Marking and stripping write exact UTF-8 to stdout with no added newline; they never rewrite the input file. Validation succeeds silently. Exit codes: 0 success, 1 invalid syntax or registry code, 2 usage or I/O failure. Errors go to stderr with UTF-8 byte offsets when applicable. Mark and strip return no partial text on invalid input.

Private script codes need an accompanying document or corpus declaration, passed to the CLI explicitly (repeat `--script-map` for multiple codes):

```sh
toc mark --tag txb+Qaaa --script-map 'Qaaa=Tocharian script' 'sample'
```

Provide the same declaration when validating or stripping that text. The [offline registry snapshot](registry/README.md) documents its sources and regeneration.

### Scope

The CLI processes explicitly TOC-enabled plain text; it does not interpret Markdown literal regions, determine the actual language of text, infer punctuation ownership, translate, detect code switches, or install keyboard input methods. Reserved sequences inside literal text are outside the core domain. Use the CLI only on the intended region; a valid, representable payload round-trips exactly through mark and strip.

## Licensing

- [Specification and documentation — CC BY 4.0](LICENSES/CC-BY-4.0.txt)
- [CLI and Auto TOC source code — MIT](LICENSES/MIT.txt)

See [LICENSE](LICENSE) for the exact scope of each license. Attribution: TOC contributors (Cybernoesis).

Project: Cybernoesis.
