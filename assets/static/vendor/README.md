# Vendored JavaScript

These files are served directly by Loco at `/static/vendor/`. They are
committed so the app runs offline and needs no Node.js, Ruby, or runtime CDN.

| File | Package | Version | Source | License |
|---|---|---|---|---|
| `@hotwired--stimulus.js` | `@hotwired/stimulus` | 3.2.2 | <https://ga.jspm.io/npm:@hotwired/stimulus@3.2.2/dist/stimulus.js> | MIT |
| `dayjs.js` | `dayjs` | 1.11.23 | <https://ga.jspm.io/npm:dayjs@1.11.23/dayjs.min.js> | MIT |

`config/importmap.lock.json` is the machine-readable pin record (source URL,
version, destination, SHA-256). Add or upgrade a library with:

```sh
./bin/importmap pin dayjs@1.11.23
./bin/importmap check
```

The downloader strips `sourceMappingURL` comments and prepends a provenance
header such as:

```js
// dayjs@1.11.23 downloaded from https://ga.jspm.io/npm:dayjs@1.11.23/dayjs.min.js
```

`assets/static/javascript/stimulus-loading.js` is adapted from
[`stimulus-rails`](https://github.com/hotwired/stimulus-rails/blob/main/app/assets/javascripts/stimulus-loading.js)
(MIT, Copyright (c) 2021 Basecamp) and is not part of the vendor directory.

## Licenses

Both vendored packages are MIT licensed.

Stimulus: Copyright © 2021 Basecamp, LLC.

Day.js: Copyright (c) 2018-present, iamkun.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
