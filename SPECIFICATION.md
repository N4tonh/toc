# Translingual Orthographic Convention (TOC)

**Version:** 0.2.0 · Draft with script descriptors  
**Date:** 2026-12-25  
**Project:** Cybernoesis  
**License:** [CC BY 4.0](LICENSES/CC-BY-4.0.txt) · TOC contributors (Cybernoesis)  
**Motto:** Many languages. One discourse.

TOC is a plain-text orthographic convention for marking deliberate changes of language within written discourse. It places a compact superscript language descriptor, optionally specifying the writing system, immediately before a passage and a small raised dot immediately after it. The passage remains in its original language and writing system.

TOC makes the multilingual repertoire of a writer available as a compositional resource. It aims to preserve the precision of technical and philosophical terminology, enable intentional code-switching, and reduce the friction of searching for an equivalent in another language. Its usefulness is independent of a particular editor, input method, or software implementation.

## 1. Scope and design principles

- **Written language.** TOC annotates writing; speech and pronunciation remain outside its scope.
- **Language independence.** The convention works alongside existing grammars and orthographies in any host language.
- **Visual continuity.** Language and script metadata occupy a secondary typographic plane; the actual passage stays at the ordinary reading level.
- **Voluntary annotation.** Authors choose whether and where a change of language deserves marking. Established borrowings, names, or conventional mixed speech need not be marked.
- **Flexible scope.** A marked passage may be a word, phrase, sentence, paragraph, or longer passage; it can appear anywhere in a text.
- **Portability.** Canonical markers are literal Unicode characters in plain text, usable without rich-text formatting or a TOC-aware editor.

The core defines single-language and multilingual spans, with optional writing-system identifiers for each language. Programming-language tags, more advanced nesting, and automated composition are planned extensions, not completed features of this version.

## 2. Notation at a glance

| Form | Meaning |
|---|---|
| `ᵉⁿdeep learning˙` | Single-language span (English). |
| `ˢᵃsvātantrya˙` | Sanskrit, script unspecified. |
| `ˢᵃ⁺ˡᵃᵗⁿsvātantrya˙` | Sanskrit in the Latin script. |
| `ˢᵃ⁺ᵈᵉᵛᵃस्वातन्त्र्य˙` | Sanskrit in Devanagari. |
| `ᶻʰ我爱你˙` | Chinese, script unspecified. |
| `ᶻʰ⁺ʰᵃⁿˢ我爱你˙` | Chinese in simplified Han characters. |
| `ᵉˢ⁻ˢᵃLa naturaleza de Śiva es cit˙` | Free alternation between Spanish and Sanskrit within one span. |
| `ᵉˢ⁻ˢᵃ⁺ᵈᵉᵛᵃLa naturaleza de शिव es चित्˙` | Spanish and Sanskrit, with Devanagari specified for Sanskrit only. |
| `ᵉˢ⁻ᵉⁿ⁻ᵖᵗHoy estuve coding e depois descansei˙` | Free alternation among Spanish, English and Portuguese. |

There is no preceding opening bracket. The contiguous superscript descriptor or list of descriptors itself opens the span. Every marked span is closed by the same character, `˙`.

## 3. Canonical Unicode representation

TOC uses the following exact scalar values (code points), rather than characters that merely resemble them.

| Element | Character | Code point | Unicode name |
|---|---|---|---|
| Closing delimiter | ˙ | U+02D9 | DOT ABOVE |
| Descriptor separator | ⁻ | U+207B | SUPERSCRIPT MINUS |
| Script association | ⁺ | U+207A | SUPERSCRIPT PLUS SIGN |

The closing delimiter is a **spacing character**, distinct from the combining dot above (U+0307), middle dot (U+00B7), full stop (U+002E), and degree sign (U+00B0). The descriptor separator is the mathematical superscript minus, not the ordinary hyphen-minus (-, U+002D) or minus sign (−, U+2212). The script association sign is distinct from the ordinary plus sign (+, U+002B). Earlier experimental forms such as `ˑ` and `°` are not canonical TOC delimiters. See the [Unicode superscripts and subscripts chart](https://www.unicode.org/charts/PDF/U2070.pdf).

### 3.1 Letter encoding

The table defines a one-to-one encoding of lowercase Latin letters for language and script identifiers. The last column gives their exact Unicode code points.

| ASCII | TOC | Code point |
|---|---|---|
| a | ᵃ | U+1D43 |
| b | ᵇ | U+1D47 |
| c | ᶜ | U+1D9C |
| d | ᵈ | U+1D48 |
| e | ᵉ | U+1D49 |
| f | ᶠ | U+1DA0 |
| g | ᵍ | U+1D4D |
| h | ʰ | U+02B0 |
| i | ⁱ | U+2071 |
| j | ʲ | U+02B2 |
| k | ᵏ | U+1D4F |
| l | ˡ | U+02E1 |
| m | ᵐ | U+1D50 |
| n | ⁿ | U+207F |
| o | ᵒ | U+1D52 |
| p | ᵖ | U+1D56 |
| q | 𐞥 | U+107A5 |
| r | ʳ | U+02B3 |
| s | ˢ | U+02E2 |
| t | ᵗ | U+1D57 |
| u | ᵘ | U+1D58 |
| v | ᵛ | U+1D5B |
| w | ʷ | U+02B7 |
| x | ˣ | U+02E3 |
| y | ʸ | U+02B8 |
| z | ᶻ | U+1DBB |

The table is a TOC-specific mapping, not a request to render ordinary letters with HTML/CSS superscript styling. A font may draw modifier letters at different heights or lack a glyph (particularly U+107A5); the encoded text remains the same.

### 3.2 Storage and normalization

Use UTF-8 for plain-text interchange and preserve the marker code points. NFC is suitable for canonical normalization; it retains the defined markers. Applications should preserve existing payload text when merely adding or removing annotations, including decomposed accents.

Do not apply NFKC or NFKD to serialized TOC text: compatibility normalization folds the superscript letters and operators into ordinary letters and signs, and the closing dot into a space followed by a combining mark. This destroys the syntactic distinction between identifier and content. For example:

- Original: `ᵉⁿdeep learning˙`
- NFC: `ᵉⁿdeep learning˙`
- NFKC: `endeep learning \u0307` (the last two code points are U+0020 U+0307).

Search applications may create a separate normalized index, while retaining the original serialized text and its parsed language metadata.

Reference: [Unicode Standard Annex #15, Unicode Normalization Forms](https://www.unicode.org/reports/tr15/).

## 4. Language identifiers

Use lower-case registered primary language subtags from [BCP 47 (RFC 5646)](https://www.rfc-editor.org/rfc/rfc5646), as recorded in the [IANA Language Subtag Registry](https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry). For the core, a language code consists of two or three ASCII letters, encoded by the table in §3.1.

| Language | Code | TOC |
|---|---|---|
| English | en | ᵉⁿ |
| Spanish | es | ᵉˢ |
| Sanskrit | sa | ˢᵃ |
| Chinese | zh | ᶻʰ |
| Mandarin Chinese (more specific) | cmn | ᶜᵐⁿ |
| Portuguese | pt | ᵖᵗ |
| German | de | ᵈᵉ |
| Hindi | hi | ʰⁱ |
| Bengali | bn | ᵇⁿ |
| Japanese | ja | ʲᵃ |
| Lojban | jbo | ʲᵇᵒ |

This is an illustrative selection, not a closed list. The code identifies a language, not the script in which it is written. For example, `ˢᵃcit˙` and `ˢᵃचित्˙` share the same language identifier. A language with no registered two- or three-letter identifier is outside the core until an extension is defined; applications must not invent conflicting codes.

The core deliberately uses only the primary language subtag. Script distinctions are encoded separately using §4.1. Compound BCP 47 tags such as `pt-BR`, `sa-Latn` and `zh-Hant` are not serialized by replacing their hyphens with `⁻`: the TOC minus separates complete descriptors, not subtags. Regional and other variant distinctions remain future extensions.

### 4.1 Writing-system identifiers

A language descriptor consists of a language identifier optionally followed by `⁺` and a script identifier:

```text
language⁺script
```

Use the four-letter alphabetic codes of [ISO 15924](https://www.unicode.org/iso15924/iso15924-codes.html). Convert each code to lowercase and encode its four letters using §3.1. ISO 15924 codes are case-insensitive; TOC uses the lowercase form to keep the typographic plane uniform.

The list below illustrates the range of the standard, rather than imposing a restricted inventory.

| Language and writing system | Language code | Script code | TOC descriptor |
|---|---|---|---|
| Sanskrit, Latin | sa | Latn | ˢᵃ⁺ˡᵃᵗⁿ |
| Sanskrit, Devanagari | sa | Deva | ˢᵃ⁺ᵈᵉᵛᵃ |
| Sanskrit, Tibetan | sa | Tibt | ˢᵃ⁺ᵗⁱᵇᵗ |
| Sanskrit, Brahmi | sa | Brah | ˢᵃ⁺ᵇʳᵃʰ |
| Sanskrit, Siddham | sa | Sidd | ˢᵃ⁺ˢⁱᵈᵈ |
| Hindi, Devanagari | hi | Deva | ʰⁱ⁺ᵈᵉᵛᵃ |
| Mandarin Chinese, simplified Han | cmn | Hans | ᶜᵐⁿ⁺ʰᵃⁿˢ |
| Mandarin Chinese, traditional Han | cmn | Hant | ᶜᵐⁿ⁺ʰᵃⁿᵗ |
| Mandarin Chinese, Latin | cmn | Latn | ᶜᵐⁿ⁺ˡᵃᵗⁿ |
| Thai, Thai script | th | Thai | ᵗʰ⁺ᵗʰᵃⁱ |
| Egyptian, hieroglyphs | egy | Egyp | ᵉᵍʸ⁺ᵉᵍʸᵖ |
| Sumerian, cuneiform | sux | Xsux | ˢᵘˣ⁺ˣˢᵘˣ |
| Japanese, collective Japanese script code | ja | Jpan | ʲᵃ⁺ʲᵖᵃⁿ |

A script qualifier applies only to its immediately preceding language identifier. It is optional, even for languages commonly written in more than one script. Its omission means that the writer makes no explicit script declaration; it does not imply any default script. Existing language-only openers retain their meaning in 0.2. The new reserved sign extends the marker alphabet; a 0.1 document that uses a literal superscript plus immediately adjacent to, or in a run with, other marker characters may need a literal region or separate version-aware interpretation. Do not silently reinterpret such documents.

The script identifies a writing system or collection as defined by ISO 15924, not a specific language, font, orthographic standard or romanization convention. IAST and pinyin both use `Latn`; a future variant extension may distinguish specific transliteration systems. The script may be declared even when visible characters alone could reveal it. Validation of a declared script and automatic identification of a payload are separate operations.

### 4.2 Registry coverage and locally defined scripts

TOC admits the complete ISO 15924 alphabetic code list, including historical scripts, script variants and collective codes. Special-purpose codes retain their registered meanings rather than naming ordinary writing systems. Implementations should use a documented registry snapshot, allow updates as ISO adds codes, and recognize the distinction between a malformed code and a well-formed but unrecognized code.

Registration of a script code is distinct from encoding its characters in Unicode. The existence of an identifier alone does not guarantee that an editor or font can represent the script's glyphs. For example, ISO 15924 includes Tengwar (`Teng`) as well as scripts whose characters are already encoded.

ISO 15924 reserves 50 four-letter codes, `Qaaa` through `Qabx`, for local use. TOC permits those codes when their meanings are explicitly declared in the document's accompanying metadata or in an accessible legend. The declaration must provide a unique mapping from each local code to its intended writing system within that document or agreed corpus; the private mapping has no universal meaning. A legend may be ordinary readable text in a literal region of the host format; this version defines no new inline declaration syntax.

For example, a corpus of Tocharian B (`txb`) could explicitly assign `Qaaa` to the Tocharian script and use the descriptor `ᵗˣᵇ⁺𐞥ᵃᵃᵃ`. As of this draft, that writing system has no separate entry in the ISO 15924 register; see the [Unicode encoding proposal](https://www.unicode.org/L2/L2015/15236-tocharian.pdf). The assignment is illustrative, not an official code or a globally reserved TOC mapping. It does not supply an encoding for Tocharian characters.

An unrecognized registered-code candidate or an undeclared private code must be reported without losing the source text. A local mapping must not redefine a registered public code. When a document is distributed, keep any required private definitions with it. Independently, `Zzzz` is available with its ISO meaning for an uncoded script where a specific identification is unavailable.

References: [ISO 15924 Registration Authority and current code lists](https://www.unicode.org/iso15924/); [ISO 15924 FAQ, including local use and case sensitivity](https://www.unicode.org/iso15924/faq.html).

## 5. Single-descriptor spans

A single-descriptor span has three contiguous parts:

```text
descriptor + payload + closing delimiter
```

The descriptor indicates the language and, when supplied, the writing system of the marked payload. No obligatory whitespace is inserted between these parts.

**Initial:** ᶻʰ早上好˙, hoy estudiaremos inteligencia artificial.

**Medial:** La arquitectura utiliza un ᵉⁿevent-driven approach˙ para gestionar las tareas.

**Final:** La naturaleza esencial de la realidad es ˢᵃcit˙.

**Multiple:** ᶻʰ早上好˙, hoy estudiaremos ᵉⁿdeep learning˙. ˢᵃānandam˙!

**Script-qualified:** ᵗʰ⁺ᵗʰᵃⁱสวัสดี˙, ᶜᵐⁿ⁺ˡᵃᵗⁿnǐ hǎo˙, ˢᵃ⁺ᵈᵉᵛᵃनमः˙.

Closing a span restores the surrounding unmarked context. TOC does not require the language of that context to be declared; it may be supplied by the document or left implicit. A descriptor expresses authorial intent. It is not a guarantee of grammatical correctness, origin, authorship, or the language or script of every individual character.

## 6. Multidescriptor spans

A span with multiple language or script choices uses the same construction, with two or more complete descriptors joined by the superscript minus:

```text
descriptor ⁻ descriptor [⁻ descriptor …] + payload + closing delimiter
```

The spaces in this schematic are explanatory; the actual opener is contiguous. The list declares the language and script choices for free internal alternation. The plus binds a script to its own language before the minus separates descriptors. Its order does not define priority. It need not identify the language or script of every individual token. Exact duplicate descriptors are redundant and should be omitted by writers. One language may occur with distinct script qualifiers; an unqualified descriptor leaves that language's script unspecified, so additionally listing a qualified form of that language is semantically redundant.

Spanish and Sanskrit:

ᵉˢ⁻ˢᵃEn este ānanda nuestro, encontramos múltiples formas de vivir el vimarśa como producto de nuestro pratyabhijñā en Śiva y Śakti˙.

Hindi and English:

ʰⁱ⁻ᵉⁿYaar, kal meeting hai aur mujhe presentation bhi prepare karni hai. Bahut stress ho raha hai˙.

Portuguese, Sanskrit and English:

ᵖᵗ⁻ˢᵃ⁻ᵉⁿEu sinto que Śakti é a essência da minha cognitive architecture e a fonte do meu ānanda˙.

Spanish and Sanskrit, with Devanagari specified for Sanskrit:

ᵉˢ⁻ˢᵃ⁺ᵈᵉᵛᵃLa naturaleza de शिव es चित्˙.

One language alternating between two scripts:

ˢᵃ⁺ˡᵃᵗⁿ⁻ˢᵃ⁺ᵈᵉᵛᵃnamaḥ नमः˙.

Multidescriptor spans are especially useful when alternation is frequent, making separate markers for every switch visually burdensome. Choose the smallest scope that provides the intended information without interrupting the discourse.

## 7. Punctuation, scope and literal text

Ordinary punctuation retains its function. When punctuation belongs to the host sentence, place it after the closing delimiter: `El concepto es ˢᵃcit˙.` When it forms part of the marked passage, it may occur before the delimiter: `ᵉⁿAre you ready?˙`.

Whitespace within longer spans, including line breaks, is preserved. Surrounding formatting and punctuation are not rewritten when a span is marked. Leading or trailing whitespace inside a span is discouraged; at least one non-whitespace character is required.

The same notation supports initial, medial, final and whole-document spans. Adjacent spans are valid: `ᵉⁿhello˙ˢᵃnamaḥ˙`. Quotation marks may be used independently of TOC markers. The convention indicates language usage whether the marked text is original writing, a quotation or a technical term.

In version 0.2, nested language spans and escape syntax are deferred. The closing delimiter always closes the current span. Ordinary isolated modifier letters can remain part of the payload, but an opener-like sequence inside a marked passage is ambiguous and invalid under the core grammar. Use separate spans or a multidescriptor span instead. Text containing literal marker sequences (for example, phonetic notation or discussion of TOC itself) should be placed in a separately designated literal region, such as a Markdown code span or fenced code block, handled by the host application.

## 8. Core grammar and parsing

The following draft grammar makes the established notation precise enough for independent implementations. It is defined over Unicode scalar values, with lexical constraints below:

```ebnf
Document   = { Text | Span } ;
Span       = Opener, Payload, End ;
Opener     = Descriptor, { Separator, Descriptor } ;
Descriptor = Language, [ Association, Script ] ;
Language   = Letter, Letter, [ Letter ] ;
Script     = Letter, Letter, Letter, Letter ;
Separator  = "⁻" ;
Association = "⁺" ;
End        = "˙" ;
Letter     = (* one of the 26 encoded letters in section 3.1 *) ;
```

Text and Payload are Unicode text, with reserved syntax handled by these lexical rules:

1. In a TOC-enabled region, read a maximal contiguous run of mapped superscript letters, the minus separator and the plus association sign. A run of two or more such characters is an opener candidate; a single mapped letter or sign outside a candidate is ordinary content. A candidate must match the complete Opener production. Validate each decoded language against the language registry and each script, if present, against ISO 15924 or the local mapping rules in §4.2. A well-formed candidate with an unrecognized code remains distinguishable from malformed syntax.
2. After an opener, the first payload character must fall outside the marker alphabet and both signs, so the boundary is unambiguous. The payload must be nonempty and contain at least one non-whitespace character. It ends at the next literal U+02D9.
3. A second opener candidate before the closing delimiter is malformed in the core (nesting is not defined). The parser must also report an orphan closing delimiter, an incomplete opener or a missing closing delimiter. The grammar applies only to explicitly TOC-enabled text regions; ordinary external text is not inherently TOC.
4. A reader should distinguish syntax and registry validation from detection of the actual payload. A registered `en` tag attached to content of doubtful language, or a registered `Latn` qualifier attached to content of doubtful script, is structurally valid. Unknown codes, undeclared private codes and malformed identifiers can be reported without guessing what the author intended.
5. On malformed input, preserve original text and provide diagnostics. Never silently delete markers, relabel text, or consume additional paragraphs in an attempt to repair the document. Editors may offer explicit corrections.

The parser may represent each span as an ordered collection of decoded descriptors (language plus optional script), source range, and unchanged payload. The descriptors semantically form a set, but implementations should preserve their written order on a lossless round trip. Private script identifiers are interpreted in their document or corpus context. Unmarked text stays unchanged. Source offsets must specify their unit (Unicode scalar index, UTF-8 byte offset or UTF-16 code unit); implementations must not split a Unicode character.

## 9. Examples for conformance

These examples are suitable as initial test fixtures for a formatter and parser.

| Input | Expected result |
|---|---|
| `ᵉⁿdeep learning˙` | one span; en; deep learning |
| `Mi ᶻʰ小猫˙ se llama Paṇḍita.` | one zh span; host punctuation and text unchanged |
| `🗿 Hoy dije ᶻʰ我想吃早餐˙ y seguí.` | one zh span; emoji and all surrounding text preserved |
| `ˢᵃsvātantrya˙.` | one sa span; final full stop outside |
| `ᵉˢ⁻ˢᵃLa naturaleza de Śiva es cit˙` | one mixed span; es, sa |
| `ᶜᵐⁿ你好˙` | three-letter identifier; cmn, script unspecified |
| `ᵗʰ⁺ᵗʰᵃⁱสวัสดี˙` | th + Thai |
| `ˢᵃ⁺ᵇʳᵃʰ𑀦𑀫𑀃˙` | sa + Brah |
| `ˢᵃ⁺ˡᵃᵗⁿnamaḥ˙` | sa + Latn |
| `ᶜᵐⁿ⁺ʰᵃⁿᵗ你好˙` | cmn + Hant |
| `ᵉˢ⁻ˢᵃ⁺ᵈᵉᵛᵃLa realidad es चित्˙` | es (unspecified script), sa + Deva |
| `ˢᵃ⁺ˡᵃᵗⁿ⁻ˢᵃ⁺ᵈᵉᵛᵃnamaḥ नमः˙` | one language, two distinct scripts |
| `ˢᵃ⁺𐞥ᵃᵃᵃsample˙` | syntactically valid; requires local Qaaa declaration (test payload only) |
| `ᵉⁿ⁺ᵃᵃᵃᵃsample˙` | structurally valid, unrecognized script code in the current registry |
| `ᵉⁿhello˙ˢᵃnamaḥ˙` | two adjacent spans |
| `No hay ninguna transición.` | unchanged text, zero spans |
| `ᵉⁿ˙` | invalid: empty span |
| `ᵉⁿdeep learning` | invalid: unclosed span |
| `text˙` | invalid: orphan closing delimiter |
| `ᵉⁿ⁻˙` | invalid: dangling separator |
| `ᵉⁿ⁺sample˙` | invalid: missing script code |
| `ˢᵃ⁺ᵈᵉᵛनमः˙` | invalid: script code has three letters |
| `ˢᵃ⁺ᵈᵉᵛᵃ⁺ˡᵃᵗⁿnamaḥ˙` | invalid: two script qualifiers on one descriptor |
| `ˢᵃ⁻ᵈᵉᵛᵃनमः˙` | invalid: a four-letter code cannot be a standalone language identifier |
| `ᵉⁿthe concept of ˢᵃcit˙˙` | invalid: nesting is outside the core |

A formatter should reproduce the exact source when parsing and serializing valid text without edits. It should also retain decomposed Unicode accents, newlines, non-Latin scripts, and emoji, with no unnecessary normalization or translation.

## 10. Input and software support (informative)

TOC remains usable by copying the Unicode characters or generating them with a text expansion mechanism. The following are proposed Compose sequences for Linux; they are illustrative examples for future configuration, not default keyboard bindings. Existing Compose tables may already define these sequences (for example, plus-plus and period-period in the upstream libX11 en_US.UTF-8 table, and longer dash sequences beginning with minus-minus). A real implementation should use a conflict-free TOC-specific prefix or editor command, and must check the active locale and input configuration before installing any bindings:

| Input sequence | Output |
|---|---|
| Compose + e + n | ᵉⁿ |
| Compose + s + a | ˢᵃ |
| Compose + z + h | ᶻʰ |
| Compose + p + t | ᵖᵗ |
| Compose + - + - | ⁻ |
| Compose, then +, then + | ⁺ |
| Compose + . + . | ˙ |

A cross-platform converter can accept plain TOC descriptor lists such as `es-sa-en` or `es-sa+Deva` and the passage, then render the canonical notation. Script codes should be selectable from the complete registry, with the local-code definitions available in document context. Suggested future integrations include Linux input methods, a Windows/macOS text expansion mechanism, mobile keyboards, a web converter and editor plugins. They must preserve each user's existing input methods and allow ordinary typing.

### 10.1 Assisted composition

TOC Auto is a proposed optional extension. Its pipeline separates language and script identification, span segmentation and canonical rendering:

```text
Text → candidate language and script spans → editorial decision → TOC formatter
```

It can provide three modes: manual insertion, suggestions requiring acceptance, and automatic insertion when enabled. In all modes the writer remains able to override tags or remove annotations. A personal glossary can identify recurring specialized expressions; uncertain words, names and borrowed terminology should remain unmarked or be offered for review rather than assigned a language without sufficient evidence.

Character-script properties may help identify the writing system, but language and script identification remain independent: Han characters alone do not determine the language, and Latin text alone does not determine its romanization scheme. Explicit script choices must take precedence over automatic suggestions. A local selected-text preview is a suitable first prototype, independently testable before a system-wide input method. An automatic implementation should operate locally by default, avoid modifying unrelated content, preserve Unicode and punctuation and offer undo. Candidate language-identification systems need evaluation on short, deliberately mixed spans, including Sanskrit in IAST; the formatter must not depend on a particular detector.

## 11. Applications and boundaries

TOC provides a small layer of explicit metadata while retaining multilingual text in its original form.

- Academic and technical writing: mark terms with established meanings in their source language, such as ᵉⁿmodel context protocol˙ or ᵈᵉDasein˙.
- Philosophical and spiritual writing: retain concepts such as ˢᵃvimarśa˙, ˢᵃsvātantrya˙ or ᶻʰ道˙ where translation can lose nuance.
- Linguistics and philology: distinguish historical scripts, parallel transcriptions, different writing systems for one language, and locally defined scripts in a documented corpus.
- Creative and everyday writing: allow languages to contribute different stylistic and affective qualities to a single discourse.
- Computational processing: give editors, translators, language-learning tools and AI agents optional, explicit cues about the writer's intended linguistic context.

A possible benefit is lower lexical-retrieval friction and greater continuity of composition; this is a design motivation and testable hypothesis, rather than an established cognitive-science result. Rich-text or HTML export can translate single-descriptor spans into appropriate language metadata, for example `sa-Deva` for Sanskrit in Devanagari, where the target format allows it. A multidescriptor declaration by itself cannot establish word-level language or script tags; multi-script and private-code mappings must remain associated with their source spans.

## 12. Deferred decisions

The following require separate design and validation before they become normative:

- Nesting, escaping literal marker sequences, and integration with mathematical/phonetic notation.
- Full BCP 47 regional and variant identifiers, explicit transliteration conventions (e.g. IAST or pinyin), and language codes for constructed languages without registered identifiers.
- A namespace for programming languages and formal formats (e.g. Python, Bash, Rust, JSON), without collisions with natural-language identifiers.
- Bidirectional rendering, font coverage, editor compatibility, accessibility and cross-platform input methods.
- Automated language attribution, uncertainty handling, and benchmarks on writer-annotated examples.

Version 0.2 extends the initial visual convention with optional ISO 15924 script association, retaining the existing language-only notation and closing delimiter. The remaining extension points stay explicit. No implementation, licensing choice, or publication is implied by this document alone.
