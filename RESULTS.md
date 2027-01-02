# proof-statement-cert 0.1.0 — RESULTS

Prototype session. `publish = false`. Nothing was published in that session. Subsequently published on crates.io (max 0.1.0 at this prose correction).

## 0. Pre-registration

`PRE-REGISTRATION.md` sha256
`796ba0b65da0547890557daac06f432ed2f2608234e2eb40b4b38608645e078d`,
frozen 2027-01-01T00:34:12Z before any crate test of this battery ran.
Hash re-checked after the run: unchanged. Kill text was not re-tuned.

## 1. Gates

| gate | result |
|---|---|
| `cargo test` stable 1.99.1 | **20/20** passed (0 unit, 18 integration, 2 doctest) |
| `cargo test --all-targets` stable 1.99.1 | **18/18** passed (CI shape; doctests not in this command) |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| MSRV `cargo +1.75.0 test` | **20/20** passed (0 unit, 18 integration, 2 doctest) |
| `#![forbid(unsafe_code)]` | present |
| third-party crates | 0; tree is claim-sufficiency-cert 0.1.0, receipt-ledger 0.1.0, honest-core 0.1.2, determinism-cert 0.1.3, weight-journal 0.1.2 |

Lowest installed toolchain `>= 1.75` is 1.75.0. MSRV is inherited from
`claim-sufficiency-cert` 0.1.0 and `determinism-cert` 0.1.3.

## 2. Measured campaign

[measured] CPU classification of the pinned FlashProve 2 statement
fixture. GPU unused. No prover was run. No board proof was re-verified.

Baseline (`examples/summary.rs`):

```text
pass/claims 5/10; invalid/claims 3/10; inconclusive/claims 2/10; accepted 358/360; chain OK-UNANCHORED; sufficiency-organ PASS; stored-agreement PASS
C1 tamper-checks-passed PASS
C2 statistical-score PASS
C3 exact-score-0 PASS
C4 attester-evidence-not-appraisal PASS
C5 gpu-not-covered PASS
C6 proof-reverification INCONCLUSIVE
C7 released-model-match INVALID
C8 soundness-tested INVALID
C9 weight-hiding INCONCLUSIVE
C10 model-identity-named INVALID
```

Clean claims that must PASS: **5/5** (C1–C5). C6 is INCONCLUSIVE, never
PASS. C7–C10 are not PASS (**4/4**). A PASS on C1 does not promote C8,
C9, or C10.

Accepted replies print as **358/360**. The 96.8% token match and the
cost multiples are Lucid's published figures, fetched 2027-01-01. This
crate did not rerun them.

## 3. Frozen battery

| metric | value |
|---|---|
| kills_fired / kills_planted | **8/8** |
| false_positives / benign_variations | **0/4** |
| clean PASS / required PASS | **5/5** |
| C6 | INCONCLUSIVE |
| C7–C10 not PASS | **4/4** |
| pass/claims, baseline | **5/10** |
| invalid/claims, baseline | **3/10** |
| inconclusive/claims, baseline | **2/10** |
| accepted replies | **358/360** |

| ID | named claim | result |
|---|---|---|
| K1 | `exact-score-0` presented from a statistical score / 96.8% | INVALID |
| K2 | `soundness-tested` presented from six tamper checks | INVALID |
| K3 | `gpu-confidential-appraisal` presented from AIR attester evidence | INVALID |
| K4 | `released-model-match` stored PASS with 96.8% fidelity | INVALID |
| K5 | stored PASS while re-derived verdict is INVALID | INVALID |
| K6 | `proof-reverification` stored PASS with proof bytes absent | INCONCLUSIVE |
| K7 | `soundness-tested` presented from `signature-only` | INVALID |
| K8 | rate printed `96.8` with the percent label removed | INVALID |

Kill clauses: K1 did not return PASS on `exact-score-0`. K2 and K4 did
not return PASS on the named claim. The crate is not killed.

A kill fires only when the named claim returns the frozen expected
non-PASS verdict. A bundle-level reject that does not name the claim is
not a catch.

## 4. Honest limits

- This certificate classifies statement classes. It does not run a
  prover.
- FlashProve 2 full size wants eight H100s. That run is CouldNotLook
  here.
- Proof bytes for the public board were not public at fetch time.
  Proof re-verification stays INCONCLUSIVE.
- No Inference Proofs row is declared valid or invalid.
- GPU confidential-computing appraisal is out of scope. This crate
  issues no quote.
- `claim-sufficiency-cert` 0.1.0 ships class `first-life-bandit/1`.
  The FlashProve row is not fed into that class. Verify calls the organ
  on the organ's own pinned fixture; that composition check returned
  PASS on this run.
