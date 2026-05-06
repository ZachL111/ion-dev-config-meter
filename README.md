# ion-dev-config-meter

`ion-dev-config-meter` explores developer tools with a small Rust codebase and local fixtures. The technical goal is to build a Rust toolkit that studies config behavior through framed sample traffic, with bounds and ordering tests and bounded memory input sets.

## Why I Keep It Small

I want this repository to be useful as a quick reading exercise: fixtures first, implementation second, verifier last.

## Ion Dev Config Meter Review Notes

The first comparison I would make is `review cost` against `change width` because it shows where the rule is most opinionated.

## Included Behavior

- `fixtures/domain_review.csv` adds cases for change width and diagnostic quality.
- `metadata/domain-review.json` records the same cases in structured form.
- `config/review-profile.json` captures the read order and the two review questions.
- `examples/ion-dev-config-walkthrough.md` walks through the case spread.
- The Rust code includes a review path for `review cost` and `change width`.
- `docs/field-notes.md` explains the strongest and weakest cases.

## Internal Model

The implementation keeps the scoring rule plain: reward signal and confidence, preserve slack, penalize drag, then classify the result into a review lane.

The Rust code keeps the review rule close to the tests.

## Try It Locally

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts/verify.ps1
```

## Validation

The same command runs the local verification path. The highest-scoring domain case is `edge` at 238, which lands in `ship`. The most cautious case is `baseline` at 129, which lands in `watch`.

## Scope

The repository is intentionally scoped to local checks. I would expand it by adding adversarial fixtures before adding features.
