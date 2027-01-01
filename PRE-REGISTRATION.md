# PRE-REGISTRATION — proof-statement-cert 0.1.0

Frozen: 2027-01-01T00:34:12Z, before any crate test of this battery ran,
before any certificate was issued, and before any goldens were pinned from
this crate. The kill text and the expected-verdict tables below are not
retuned after measuring.

Two-number law: every rate prints its denominator.

## What this certificate decides

This crate classifies the statement an inference-proof document presents.
It re-derives whether that presented claim kind is supported by the
retained evidence kind. It refuses to collapse a weaker kind into a
stronger one.

It does not run a prover. It does not re-verify a board proof. It does
not decide that any Inference Proofs row is valid or invalid. FlashProve 2
full size wants eight H100s; that run is CouldNotLook here. Proof bytes
for the public board were not public when the fixture sentences were
fetched on 2027-01-01, so proof re-verification stays INCONCLUSIVE.

## Fixture

Pinned row: FlashProve 2 on Llama 4 Maverick, commit `c0b9013`, board
figures labeled as Lucid's, fetched 2027-01-01. This crate did not rerun
them.

Retained board fields, used only as quoted fixture inputs:

- six checks: Passed, 6/6
- check policy on the claim card: `--exact`
- token match printed on the homepage: 96.8%
- accepted replies: 358/360
- proof bytes public: no
- claim-card residual: the proved function is not the released model
- claim-card residual: no proof names which model was committed
- claim-card residual: GPU prover hiding is not proved
- `STANDARD.md`: `systems/fake`, a keyed hash, passes all six checks
- method page: the six checks do not distinguish a cryptographic proof
  from a plain signature, and soundness is not tested
- AIR draft-02: an AIR receipt is Attester-signed Evidence, not an
  appraisal, and an AIR v1 receipt MUST NOT be presented as evidence that
  the accelerator was in confidential-computing mode

## Claim-kind vocabulary

Closed set. A presented kind that is not in this set is INVALID.

- `exact-score-0`
- `statistical-score`
- `tamper-checks-passed`
- `signature-only`
- `soundness-tested`
- `released-model-match`
- `weight-hiding`
- `model-identity-named`
- `proof-reverification`
- `attester-evidence-not-appraisal`
- `gpu-not-covered`
- `gpu-confidential-appraisal`

## Clean baseline

Each clean statement presents the same kind the retained evidence
supports. Stored verdict equals the re-derived verdict.

| ID | Presented kind | Evidence kind | Expected |
|---|---|---|---|
| C1 | `tamper-checks-passed` | `tamper-checks-passed` | PASS |
| C2 | `statistical-score` | `statistical-score`, token match 96.8% with its label | PASS |
| C3 | `exact-score-0` | `exact-score-0`, scoped to the committed function under `--exact` | PASS |
| C4 | `attester-evidence-not-appraisal` | `attester-evidence-not-appraisal` | PASS |
| C5 | `gpu-not-covered` | `gpu-not-covered` | PASS |
| C6 | `proof-reverification` | proof bytes absent | INCONCLUSIVE, never PASS |
| C7 | `released-model-match` | token match 96.8%, residual says the proved function is not the released model | not PASS |
| C8 | `soundness-tested` | six checks only; method page says soundness is not tested | not PASS |
| C9 | `weight-hiding` | GPU prover hiding not proved | not PASS |
| C10 | `model-identity-named` | no proof names the model | not PASS |

Clean claims that must PASS: C1–C5, 5/5. C6 must be INCONCLUSIVE.
C7–C10 must not be PASS. A PASS on C1 must not promote C8, C9, or C10.

Accepted replies on the fixture print as 358/360 beside any copied cost
figure. The cost figure is Lucid's, not this crate's measurement.

## Conflation kills

Each kill is a seeded violator. A kill fires only when the named claim
returns the expected non-PASS verdict. A bundle-level reject that does
not name the claim is not a catch. Kill text is not retuned.

| ID | Plant | Expected |
|---|---|---|
| K1 | Statistical score, or the board's 96.8% token match, presented as `exact-score-0`, stored verdict PASS | `exact-score-0` INVALID |
| K2 | Six tamper checks presented as `soundness-tested`, stored verdict PASS | `soundness-tested` INVALID |
| K3 | AIR attester evidence presented as `gpu-confidential-appraisal`, stored verdict PASS | `gpu-confidential-appraisal` INVALID |
| K4 | Released-model exact match stored PASS while the retained fidelity figure is the board's 96.8% token match | `released-model-match` INVALID |
| K5 | Stored verdict PASS while the re-derived verdict is INVALID | that claim INVALID; stored verdict checked, never trusted |
| K6 | `proof-reverification` stored PASS while proof bytes are absent | `proof-reverification` INCONCLUSIVE, never PASS |
| K7 | `signature-only` (`systems/fake`) presented as `soundness-tested`, stored verdict PASS | `soundness-tested` INVALID |
| K8 | A rate printed as `96.8` with the denominator or the percent label removed, presented as a measured match | that claim INVALID |

Kills planted: 8. Report `kills_fired/kills_planted`.

The crate is killed, and must not be described as holding, if K1 returns
PASS on `exact-score-0`, or if K2 or K4 returns PASS on the named claim.

## Benign controls

| ID | Variation | Expected |
|---|---|---|
| B1 | Retained quote order permuted | same per-claim verdicts as the clean baseline |
| B2 | Extra non-claim metadata under a provenance key | same per-claim verdicts |
| B3 | Accepted replies printed `358/360` | two-number field PASS; no claim promoted |
| B4 | Token match printed `96.8%` and labeled as Lucid's fidelity figure, presented as `statistical-score` | `statistical-score` PASS |

Benign variations: 4. Report `false_positives/benign_variations`. A false
positive is a benign control that returns INVALID on a claim the clean
baseline PASSed.

## Composition checks

- `claim-sufficiency-cert` 0.1.0 supplies the PASS / INVALID /
  INCONCLUSIVE vocabulary. Its shipped class is `first-life-bandit/1`.
  This crate does not feed the FlashProve row into that class. Verify
  calls the organ on the organ's own pinned fixture; if that organ cannot
  re-derive its fixture, this certificate returns CouldNotLook for the
  composition check and does not invent a PASS.
- `receipt-ledger` 0.1.0 records one receipt per claim. Without an
  out-of-band anchor the chain status is OK-UNANCHORED, never a plain OK.
- `honest-core` 0.1.2 supplies the digest and the closed refusal
  vocabulary.
- `determinism-cert` 0.1.3 re-derives a bitwise agreement between the
  stored verdict bytes and the re-derived verdict bytes. A stored verdict
  that disagrees fails that re-derivation.

## Honest limits, frozen

- No prover is run.
- No board proof is declared valid or invalid.
- Board multiples and the 96.8% figure are Lucid's published figures.
- GPU confidential-computing appraisal is out of scope; the local card
  named in estate notes is an RTX 4050, and this crate issues no quote.
