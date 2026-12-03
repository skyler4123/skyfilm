# Self-hosted fonts

Skyfilm serves its fonts from this directory so the app works offline and makes
no third-party requests.

| File | Family | Weight axis | Source |
|---|---|---|---|
| `inter-latin-variable.woff2` | Inter Variable | 100–900 | `@fontsource-variable/inter` 5.3.0 |
| `plus-jakarta-sans-latin-variable.woff2` | Plus Jakarta Sans Variable | 200–800 | `@fontsource-variable/plus-jakarta-sans` 5.3.0 |

Both files are the **latin** subset. That covers English and German (including
umlauts and ß). If Skyfilm later ships another script, add the matching subset
file from the same Fontsource package and register it in
`assets/tailwind/input.css`.

The fonts are licensed under the SIL Open Font License 1.1:

- `OFL-Inter.txt`
- `OFL-Plus-Jakarta-Sans.txt`

Upstream projects:

- Inter — <https://github.com/rsms/inter>
- Plus Jakarta Sans — <https://github.com/tokotype/PlusJakartaSans>
