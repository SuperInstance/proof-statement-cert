# Changelog

## 0.1.1 — 2027-01-01

Prose hygiene patch. No code change. Present-tense unpublished claims
are corrected to publication truth: `proof-statement-cert` 0.1.0 is live on crates.io.
Historical build-session measurements and dated HTTP 404 records stay.
`src/` and `tests/` are unchanged.

## 0.1.0 — 2027-01-01

First certificate for inference-proof statement classes.

- Closed claim-kind vocabulary, including `exact-score-0`,
  `statistical-score`, `tamper-checks-passed`, `signature-only`,
  `attester-evidence-not-appraisal`, and `gpu-not-covered`.
- Verifier re-derives whether a presented verdict is supported by its
  claim kind and refuses conflation.
- Stored verdict checked, never trusted.
- Pre-registered kills K1–K8 and clean baseline C1–C10.
- Composes `claim-sufficiency-cert` 0.1.0, `receipt-ledger` 0.1.0,
  `honest-core` 0.1.2, and `determinism-cert` 0.1.3.
- `publish = false` at the 0.1.0 session; subsequently published on crates.io. No prover is run. No board proof is declared valid
  or invalid.
