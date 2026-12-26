# Offline registry snapshot

Retrieved 2026-12-25. IANA registry File-Date: 2026-12-19.

- `languages.txt`: 8277 registered two- or three-letter IANA primary language subtags (exact entries, not reserved ranges).
- `scripts.txt`: 224 public ISO 15924 codes, lowercase; private-use Qaaa–Qabx are validated separately and require declarations.

Source records (only identifier values are retained):

- https://www.iana.org/assignments/language-subtag-registry/language-subtag-registry
  SHA-256: `7adc48710e4dabe92d5ebcfb706cb5a10648c3ff5b94583830975f09be762bd7`
- https://unicode.org/iso15924/iso15924.txt
  SHA-256: `98a9be293c706f7e6302e9a54ed959c36f15f53e4ca618356d80c10be2928426`

To update, download both source registries to local files, then run:

```sh
python3 scripts/update-registry.py iana.txt iso15924.txt
```

Review the code-list diff, update snapshot metadata above, and run the tests. No network is required by the compiled CLI. Code lists are factual identifiers derived from the listed public registries; no original descriptions are redistributed.
