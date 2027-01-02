# proof-statement-cert

A published inference-proof board can print several different sentences
beside one row: a token-match rate, a count of tamper checks, a check
policy, and a residual that the proved function is not the released
model. Those sentences are different claims. This crate classifies the
statement a document presents and refuses to collapse a weaker kind into
a stronger one.

A statistical score is not an exact proof. Six tamper checks are not a
soundness test. An AIR receipt is Attester-signed Evidence, and it does
not appraise a GPU. The verifier re-derives each verdict from the
presented kind, the evidence kind, and the pinned fixture. The stored
verdict is checked and never trusted.

This crate certifies statement classes. It does not run a prover. It
does not decide that any Inference Proofs row is valid or invalid.
FlashProve 2 full size wants eight H100s; that run is CouldNotLook here.
Proof bytes for the public board were not public when the fixture
sentences were fetched on 2027-01-01, so proof re-verification stays
INCONCLUSIVE.

## Using it

The fixture is FlashProve 2 on Llama 4 Maverick, commit `c0b9013`.
Board figures are Lucid's, fetched 2027-01-01. This crate did not rerun
them. Accepted replies print as `358/360`.

```rust
use proof_statement_cert::{clean_statements, issue, pinned_fixture, verify};
use claim_sufficiency_cert::ClaimVerdict;

let statements = clean_statements();
let certificate = issue(&statements).expect("clean statements issue");
let report = verify(&certificate, &statements, &pinned_fixture());
assert_eq!(report.claim("C1").unwrap().verdict, ClaimVerdict::Pass);
assert_eq!(report.claim("C3").unwrap().verdict, ClaimVerdict::Pass);
assert_eq!(
    report.claim("C6").unwrap().verdict,
    ClaimVerdict::Inconclusive
);
assert!(report.summary().contains("358/360"));
println!("{}", report.summary());
```

```text
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo run --example summary
```

## What is checked

Each statement names a presented kind and an evidence kind from a closed
vocabulary:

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

Verification order is fixed.

- Integrity: the certificate digest is checked before any stored field
  is believed.
- Parse: presented kind, evidence kind, and stored verdict are read from
  the certificate.
- Re-derivation: the verifier decides whether that presented kind is
  supported. A statistical score presented as `exact-score-0` is
  INVALID. Tamper checks presented as soundness are INVALID. AIR
  attester evidence presented as GPU confidential-computing appraisal
  is INVALID.
- Stored verdict: a stored PASS cannot promote INCONCLUSIVE, and a
  stored verdict that disagrees with a decided re-derivation is INVALID.
- Two-number: a rate printed without its percent label or denominator
  is INVALID. Accepted replies stay `358/360`.

The bundle is not collapsed to one adjective. A PASS on tamper checks
does not promote soundness, weight hiding, or model identity.

## Composition

This crate composes published organs by exact version. It does not
reimplement the hash chain, the refusal vocabulary, or the
device-agreement judge.

- `claim-sufficiency-cert` 0.1.0 supplies PASS / INVALID / INCONCLUSIVE.
  Its shipped class is `first-life-bandit/1`. This crate does not feed
  the FlashProve row into that class. Verify calls the organ on the
  organ's own pinned fixture.
- `receipt-ledger` 0.1.0 records one receipt per claim. Without an
  out-of-band anchor the chain status is `OK-UNANCHORED`.
- `honest-core` 0.1.2 supplies the digest and the closed refusal
  vocabulary.
- `determinism-cert` 0.1.3 re-derives bitwise agreement between stored
  verdict bytes and re-derived verdict bytes.

MSRV is 1.75, inherited from `claim-sufficiency-cert` 0.1.0 and
`determinism-cert` 0.1.3. The crate has no third-party dependencies.
`publish = false` at the 0.1.0 session. Subsequently published on crates.io (max 0.1.0 at this prose correction).

## What this does not do

- It does not run FlashProve, or any other prover.
- It does not re-verify board proof bytes.
- It does not declare any board proof valid or invalid.
- It does not treat Lucid's 96.8% token match, or any cost multiple, as
  a measurement made here.
- It issues no GPU confidential-computing quote.

Quoted board sentences, with fetch dates and labels, are in
`docs/source/BOARD-SENTENCES.md`. The frozen battery is
`PRE-REGISTRATION.md`.

## License

MIT OR Apache-2.0 — see [`LICENSE-MIT`](LICENSE-MIT) and [`LICENSE-APACHE`](LICENSE-APACHE).
