# Board sentences retained by proof-statement-cert

These sentences were fetched on 2027-01-01 UTC. They are quoted as the
source wrote them. This crate did not rerun the board, did not re-verify
proof bytes, and does not treat any figure below as its own measurement.

Labels:

- **[verified-by-fetch]** — the page or raw file was read on 2027-01-01.
- **[vendor-claim]** — the publisher's claim about its own system.

Two-number law: a rate is recorded with the denominator the source
printed. A source that omitted a denominator is recorded as printed.

## Inference Proofs homepage

Source: https://www.inferenceproofs.ai/
Fetched: 2027-01-01
Label: [verified-by-fetch]
Board date printed on the page: v1.0 data through 2026-12-20

> FlashProve 2 on Llama 4 Maverick. Passed, 6 of 6 checks passed.

> 96.8% Token match

> FlashProve commit c0b9013

The same page prints proving 3.9× versus serving, verify 4.9 s, and
proof size 23.0 MB. Those cost figures are Lucid's.

## FlashProve 2 runs page

Source: https://www.inferenceproofs.ai/p/flashprove/runs
Fetched: 2027-01-01
Label: [verified-by-fetch]
Sessions dated 2026-12-20

> Averages over 3 sessions on 8 × H200, 358 of 360 replies accepted.

> 96.84 % of the time, on average over replies

> Session 1 2026-12-20 · 1 120 of 120 replies accepted
> Session 2 2026-12-20 · 2 120 of 120 replies accepted
> Session 3 2026-12-20 · 3 118 of 120 replies accepted

The homepage prints token match 96.8%. The runs page prints 96.84% for
the fidelity reading. The pinned fixture retains the homepage print
96.8%, as frozen in PRE-REGISTRATION.md. Both figures are Lucid's.

The runs page also prints one-time setup 27,496 GPU-s. That figure is
Lucid's. This crate did not measure it.

## Method page

Source: https://www.inferenceproofs.ai/method
Fetched: 2027-01-01
Label: [verified-by-fetch]

> Soundness and weight secrecy are not tested, because black-box tests cannot distinguish a cryptographic proof from a plain signature (out of scope).

> Passing a check never upgrades a criterion beyond what the publisher states, since rejecting a few specific edits does not prove soundness.

## About page

Source: https://www.inferenceproofs.ai/about
Fetched: 2027-01-01
Label: [verified-by-fetch]

> Nobody outside our team has rerun these benchmarks yet.

> Bulk artifacts (proofs and model weights) stay outside git and are pinned by SHA-256 digest; proof bytes are not yet public.

## STANDARD.md

Source: https://raw.githubusercontent.com/OpenLabAIVerification/inference-proofs/main/STANDARD.md
Fetched: 2027-01-01
Label: [verified-by-fetch]

> `systems/fake` (a keyed hash over the loaded weights) passes all six checks; reason 2 keeps it off the ladder.

## REPRODUCE.md

Source: https://raw.githubusercontent.com/OpenLabAIVerification/inference-proofs/main/docs/REPRODUCE.md
Fetched: 2027-01-01
Label: [verified-by-fetch]

> The raw proof bytes are not committed to this repository and are not yet public.

> It does not prove that the run records are genuine; that needs the proof bytes (part 2) or a fresh GPU rerun (part 3).

> No outside party has rerun a Level 1 job yet, and the instructions below were not executed while writing this page.

## FlashProve 2 claim card

Source: https://raw.githubusercontent.com/OpenLabAIVerification/inference-proofs/main/systems/flashprove/claim.yaml
Fetched: 2027-01-01
Label: [verified-by-fetch]
Card names upstream commit `c0b901329435f3060a9b98720529ef1d5575ae69`

> The row checks with --exact, which "passes exact replies alone"

> **The proved function isn't the released model.**

> **No proof says which model was committed.**

> **The GPU prover is built to hide, and that isn't proved.**

> each request checked by check.py --exact

## FlashProve README 0.20.0

Source: https://raw.githubusercontent.com/anthropics/FlashProve/main/README.md
Fetched: 2027-01-01
Label: [verified-by-fetch], [vendor-claim]

> Only a score of 0 is exact, so a usual pass says less than an exact yes of FlashProve 0.16.0

> a good score over 30 or more replies is evidence, not proof, that they come from a model near this one, not at this precision.

> Route 5. Full size | From released weights to a client's verdict | Route 4 on eight H100s of 80 GB with ECC on

The eight-H100 full-size route is why a local prover run is CouldNotLook
for this crate.

## FlashProve guide/scores.md

Source: https://raw.githubusercontent.com/anthropics/FlashProve/main/guide/scores.md
Fetched: 2027-01-01
Label: [verified-by-fetch], [vendor-claim]

> G = 0 says that every token is the function's own choice

> Check its replies with `check.py --exact`, which passes nothing less

## AIR draft-02

Source: https://datatracker.ietf.org/doc/html/draft-tsyrulnikov-rats-attested-inference-receipt-02
Document date: 5 July 2026
Fetched: 2027-01-01
Label: [verified-by-fetch]
Expires: 6 January 2027

> An AIR receipt is Attester-signed Evidence, not an appraisal verdict: a RATS Verifier must appraise the referenced platform attestation before the receipt establishes TEE provenance.

> An AIR v1 receipt emitted on such a platform MUST NOT be presented as evidence that the accelerator was in a confidential-computing mode; see Section 11.7.

> A Relying Party MUST NOT infer accelerator confidentiality from an AIR v1 receipt, and a party presenting such a receipt MUST NOT represent it as covering accelerator confidentiality.

## What these sentences are used for

The certificate retains these sentences as fixture inputs. It classifies
a presented statement against them. It does not convert a Passed 6/6
row, a 96.8% token match, or an AIR receipt into a stronger claim than
the sentence itself supports.
