# Ion Dev Config Meter Walkthrough

I use this file as a small checklist before changing the Rust implementation.

| Case | Focus | Score | Lane |
| --- | --- | ---: | --- |
| baseline | change width | 129 | watch |
| stress | diagnostic quality | 196 | ship |
| edge | review cost | 238 | ship |
| recovery | safe rewrite | 187 | ship |
| stale | change width | 195 | ship |

Start with `edge` and `baseline`. They create the widest contrast in this repository's fixture set, which makes them better review anchors than the middle cases.

`edge` is the optimistic case; use it to make sure the scoring path still rewards strong signal.
