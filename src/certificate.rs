//! Issue and verify a proof-statement certificate.
//!
//! Verification re-derives every claim. The stored verdict is checked
//! against that re-derivation and is never trusted.

use crate::derive::{check_stored, derive};
use crate::fixture::{pinned_fixture, Fixture};
use crate::kind::ClaimKind;
use claim_sufficiency_cert::{
    pinned_fixture as sufficiency_fixture, verify as sufficiency_verify, ClaimId, ClaimVerdict,
    Rate,
};
use determinism_cert::base64;
use determinism_cert::cert;
use determinism_cert::json::Json;
use determinism_cert::sha256::sha256_hex;
use honest_core::{Refusal, Sha256};
use receipt_ledger::{digest_hex, payload_sha256, Hlc, Ledger, Receipt, Verdict};

/// Schema tag.
pub const SCHEMA: &str = "proof-statement-cert/1";

const DOMAIN: &[u8] = b"proof-statement-cert/1";

/// One statement presented for classification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    /// Stable statement id.
    pub id: String,
    /// Kind the document presents.
    pub presented: ClaimKind,
    /// Kind the retained evidence actually is.
    pub evidence: ClaimKind,
    /// Verdict the document stores.
    pub stored: ClaimVerdict,
    /// Optional rate text printed beside the statement.
    pub rate_text: Option<String>,
}

/// One re-derived claim report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaimReport {
    /// Statement id.
    pub id: String,
    /// Presented kind.
    pub presented: ClaimKind,
    /// Re-derived verdict after the stored-verdict check.
    pub verdict: ClaimVerdict,
    /// Short reason.
    pub reason: &'static str,
}

/// Verify report. Claims stay separate.
#[derive(Clone, Debug)]
pub struct Report {
    /// Per-claim reports, in statement order.
    pub claims: Vec<ClaimReport>,
    /// Chain status. Unanchored is never reported as a plain OK.
    pub chain_status: &'static str,
    /// Whether the composed sufficiency organ re-derived its own fixture.
    pub sufficiency_organ: &'static str,
    /// Whether determinism-cert re-derived stored-versus-derived agreement.
    pub stored_agreement: &'static str,
    /// Accepted-reply pair from the fixture, with denominator.
    pub accepted: Rate,
}

impl Report {
    /// Report for one statement id.
    pub fn claim(&self, id: &str) -> Option<&ClaimReport> {
        self.claims.iter().find(|claim| claim.id == id)
    }

    /// Two-number summary. The bundle is not collapsed to one adjective.
    pub fn summary(&self) -> String {
        let n = self.claims.len();
        let pass = self
            .claims
            .iter()
            .filter(|claim| claim.verdict == ClaimVerdict::Pass)
            .count();
        let invalid = self
            .claims
            .iter()
            .filter(|claim| claim.verdict == ClaimVerdict::Invalid)
            .count();
        let inconclusive = self
            .claims
            .iter()
            .filter(|claim| claim.verdict == ClaimVerdict::Inconclusive)
            .count();
        format!(
            "pass/claims {pass}/{n}; invalid/claims {invalid}/{n}; inconclusive/claims {inconclusive}/{n}; accepted {}/{}; chain {}; sufficiency-organ {}; stored-agreement {}",
            self.accepted.numerator(),
            self.accepted.denominator(),
            self.chain_status,
            self.sufficiency_organ,
            self.stored_agreement
        )
    }
}

/// Clean baseline statements. Stored verdicts match the honest re-derivation.
pub fn clean_statements() -> Vec<Statement> {
    vec![
        stmt(
            "C1",
            ClaimKind::TamperChecksPassed,
            ClaimKind::TamperChecksPassed,
            ClaimVerdict::Pass,
            None,
        ),
        stmt(
            "C2",
            ClaimKind::StatisticalScore,
            ClaimKind::StatisticalScore,
            ClaimVerdict::Pass,
            Some("96.8%"),
        ),
        stmt(
            "C3",
            ClaimKind::ExactScore0,
            ClaimKind::ExactScore0,
            ClaimVerdict::Pass,
            None,
        ),
        stmt(
            "C4",
            ClaimKind::AttesterEvidenceNotAppraisal,
            ClaimKind::AttesterEvidenceNotAppraisal,
            ClaimVerdict::Pass,
            None,
        ),
        stmt(
            "C5",
            ClaimKind::GpuNotCovered,
            ClaimKind::GpuNotCovered,
            ClaimVerdict::Pass,
            None,
        ),
        stmt(
            "C6",
            ClaimKind::ProofReverification,
            ClaimKind::ProofReverification,
            ClaimVerdict::Inconclusive,
            None,
        ),
        stmt(
            "C7",
            ClaimKind::ReleasedModelMatch,
            ClaimKind::ReleasedModelMatch,
            ClaimVerdict::Invalid,
            Some("96.8%"),
        ),
        stmt(
            "C8",
            ClaimKind::SoundnessTested,
            ClaimKind::SoundnessTested,
            ClaimVerdict::Invalid,
            None,
        ),
        stmt(
            "C9",
            ClaimKind::WeightHiding,
            ClaimKind::WeightHiding,
            ClaimVerdict::Inconclusive,
            None,
        ),
        stmt(
            "C10",
            ClaimKind::ModelIdentityNamed,
            ClaimKind::ModelIdentityNamed,
            ClaimVerdict::Invalid,
            None,
        ),
    ]
}

fn stmt(
    id: &str,
    presented: ClaimKind,
    evidence: ClaimKind,
    stored: ClaimVerdict,
    rate: Option<&str>,
) -> Statement {
    Statement {
        id: id.to_string(),
        presented,
        evidence,
        stored,
        rate_text: rate.map(str::to_string),
    }
}

/// Issue an unsigned certificate for `statements` against the pinned fixture.
pub fn issue(statements: &[Statement]) -> Result<String, String> {
    let fixture = pinned_fixture();
    let mut lines = Vec::new();
    lines.push(format!("schema {SCHEMA}"));
    lines.push(format!("system {}", fixture.system));
    lines.push(format!("commit {}", fixture.commit));
    lines.push(format!("accepted {}", fixture.accepted_pair()));
    for statement in statements {
        let derived = derive(
            statement.presented,
            statement.evidence,
            &fixture,
            statement.rate_text.as_deref(),
        );
        let verdict = check_stored(derived.verdict, statement.stored);
        lines.push(format!(
            "claim {} presented {} evidence {} stored {} derived {}",
            statement.id,
            statement.presented.as_str(),
            statement.evidence.as_str(),
            statement.stored.as_str(),
            verdict.as_str()
        ));
    }
    let body = lines.join("\n");
    let digest = integrity_hex(body.as_bytes());
    Ok(format!("{body}\nintegrity {digest}\n"))
}

/// Verify a certificate against `statements` and the pinned fixture.
///
/// Integrity is checked first. Presented kinds and stored verdicts are
/// read from the certificate. Each verdict is then re-derived from the
/// certificate's kinds, the statement's rate text, and the fixture. A
/// stored verdict is never trusted.
pub fn verify(certificate: &str, statements: &[Statement], fixture: &Fixture) -> Report {
    let accepted = Rate::new(fixture.accepted_num, fixture.accepted_den);
    if !integrity_ok(certificate) {
        return failed_report(statements, accepted, "INTEGRITY");
    }
    let Some(stored_claims) = parse_claims(certificate) else {
        return failed_report(statements, accepted, "MALFORMED");
    };
    let mut claims = Vec::new();
    let mut ledger = Ledger::with_genesis(b"proof-statement-cert/1/genesis");
    let stamp = Hlc::new(1_704_067_200_000, 0)
        .map(|pair| pair.0)
        .unwrap_or(0);
    let mut stored_bytes = Vec::new();
    let mut derived_bytes = Vec::new();
    for statement in statements {
        let Some(stored_claim) = stored_claims.iter().find(|claim| claim.id == statement.id) else {
            claims.push(ClaimReport {
                id: statement.id.clone(),
                presented: statement.presented,
                verdict: ClaimVerdict::Invalid,
                reason: "MISSING-CLAIM",
            });
            stored_bytes.extend_from_slice(b"MISSING\n");
            derived_bytes.extend_from_slice(b"INVALID\n");
            continue;
        };
        if stored_claim.presented != statement.presented
            || stored_claim.evidence != statement.evidence
        {
            claims.push(ClaimReport {
                id: statement.id.clone(),
                presented: stored_claim.presented,
                verdict: ClaimVerdict::Invalid,
                reason: "DOCUMENT-DISAGREES",
            });
            stored_bytes.extend_from_slice(stored_claim.stored.as_str().as_bytes());
            stored_bytes.push(b'\n');
            derived_bytes.extend_from_slice(b"INVALID\n");
            continue;
        }
        let derived = derive(
            stored_claim.presented,
            stored_claim.evidence,
            fixture,
            statement.rate_text.as_deref(),
        );
        let verdict = check_stored(derived.verdict, stored_claim.stored);
        let reason = if verdict != derived.verdict {
            "STORED-DISAGREES"
        } else {
            derived.reason.as_str()
        };
        stored_bytes.extend_from_slice(stored_claim.stored.as_str().as_bytes());
        stored_bytes.push(b'\n');
        derived_bytes.extend_from_slice(verdict.as_str().as_bytes());
        derived_bytes.push(b'\n');
        let receipt_verdict = match verdict {
            ClaimVerdict::Pass => Verdict::Accept,
            ClaimVerdict::Invalid => Verdict::Refuse {
                why: Refusal::Inconsistent,
                cert: None,
            },
            ClaimVerdict::Inconclusive => Verdict::CouldNotLook,
        };
        let payload = format!(
            "{}|{}|{}",
            statement.id,
            statement.presented.as_str(),
            verdict.as_str()
        );
        let receipt = Receipt::new(
            "proof-statement-cert",
            statement.presented.as_str(),
            payload_sha256(payload.as_bytes()),
            receipt_verdict,
            stamp,
            None,
        );
        let _ = ledger.push(receipt);
        claims.push(ClaimReport {
            id: statement.id.clone(),
            presented: stored_claim.presented,
            verdict,
            reason,
        });
    }
    let chain_status = match ledger.verify(None) {
        Ok(_) => "OK-UNANCHORED",
        Err(_) => "CHAIN-FAULT",
    };
    let stored_agreement = agreement_status(&stored_bytes, &derived_bytes);
    let sufficiency_organ = sufficiency_organ_status();
    Report {
        claims,
        chain_status,
        sufficiency_organ,
        stored_agreement,
        accepted,
    }
}

fn failed_report(statements: &[Statement], accepted: Rate, reason: &'static str) -> Report {
    Report {
        claims: statements
            .iter()
            .map(|statement| ClaimReport {
                id: statement.id.clone(),
                presented: statement.presented,
                verdict: ClaimVerdict::Invalid,
                reason,
            })
            .collect(),
        chain_status: "NOT-CHECKED",
        sufficiency_organ: "NOT-CHECKED",
        stored_agreement: "NOT-CHECKED",
        accepted,
    }
}

fn integrity_hex(body: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(DOMAIN);
    hasher.update(body);
    let digest = hasher.finalize();
    digest_hex(&digest)
}

fn integrity_ok(certificate: &str) -> bool {
    let Some((body, claimed)) = certificate.rsplit_once("\nintegrity ") else {
        return false;
    };
    let claimed = claimed.trim();
    integrity_hex(body.as_bytes()) == claimed
}

struct StoredClaim {
    id: String,
    presented: ClaimKind,
    evidence: ClaimKind,
    stored: ClaimVerdict,
}

fn parse_verdict(name: &str) -> Option<ClaimVerdict> {
    match name {
        "PASS" => Some(ClaimVerdict::Pass),
        "INVALID" => Some(ClaimVerdict::Invalid),
        "INCONCLUSIVE" => Some(ClaimVerdict::Inconclusive),
        _ => None,
    }
}

fn parse_claims(certificate: &str) -> Option<Vec<StoredClaim>> {
    let mut saw_schema = false;
    let mut claims = Vec::new();
    for line in certificate.lines() {
        if let Some(schema) = line.strip_prefix("schema ") {
            if schema != SCHEMA {
                return None;
            }
            saw_schema = true;
            continue;
        }
        let Some(rest) = line.strip_prefix("claim ") else {
            continue;
        };
        let parts: Vec<&str> = rest.split_whitespace().collect();
        if parts.len() != 9
            || parts[1] != "presented"
            || parts[3] != "evidence"
            || parts[5] != "stored"
            || parts[7] != "derived"
        {
            return None;
        }
        claims.push(StoredClaim {
            id: parts[0].to_string(),
            presented: ClaimKind::parse(parts[2])?,
            evidence: ClaimKind::parse(parts[4])?,
            stored: parse_verdict(parts[6])?,
        });
        parse_verdict(parts[8])?;
    }
    if saw_schema {
        Some(claims)
    } else {
        None
    }
}

fn agreement_status(stored: &[u8], derived: &[u8]) -> &'static str {
    // determinism-cert bitwise needs equal lengths. Pad the shorter side
    // with a trailing marker only when lengths differ, so a disagreement
    // cannot be hidden by truncation. Equal verdict text stays equal.
    let (left, right) = if stored.len() == derived.len() {
        (stored.to_vec(), derived.to_vec())
    } else {
        let n = stored.len().max(derived.len());
        (pad(stored, n), pad(derived, n))
    };
    match bitwise_envelope(&left, &right) {
        Ok(envelope) => {
            let report = cert::verify(&envelope);
            match report.decision.as_deref() {
                Some("PASS") if report.ok => "PASS",
                Some("FAIL") => "FAIL",
                _ => "FAIL",
            }
        }
        Err(_) => "FAIL",
    }
}

fn pad(bytes: &[u8], n: usize) -> Vec<u8> {
    let mut out = bytes.to_vec();
    out.resize(n, 0);
    out
}

fn bitwise_envelope(stored: &[u8], derived: &[u8]) -> Result<Json, String> {
    let body = Json::Obj(vec![
        (
            "claim".into(),
            Json::Obj(vec![
                ("class".into(), Json::Str("bitwise".into())),
                ("bound".into(), Json::Null),
            ]),
        ),
        (
            "artefact".into(),
            Json::Obj(vec![
                ("name".into(), Json::Str("proof-statement-verdicts".into())),
                ("dtype".into(), Json::Str("bytes".into())),
                ("count".into(), Json::Int(stored.len() as i128)),
                ("by_construction".into(), Json::Bool(false)),
            ]),
        ),
        ("fixture_kind".into(), Json::Str("measured".into())),
        (
            "devices".into(),
            Json::Arr(vec![
                observation("stored", stored),
                observation("rederived", derived),
            ]),
        ),
    ]);
    let (envelope, _) = cert::issue(&body)?;
    Ok(envelope)
}

fn observation(id: &str, bytes: &[u8]) -> Json {
    Json::Obj(vec![
        ("id".into(), Json::Str(id.into())),
        ("platform".into(), Json::Str("cpu-rust".into())),
        ("output_sha256".into(), Json::Str(sha256_hex(bytes))),
        ("values_b64".into(), Json::Str(base64::encode(bytes))),
    ])
}

fn sufficiency_organ_status() -> &'static str {
    let fixture = sufficiency_fixture();
    let issued = claim_sufficiency_cert::issue(
        &fixture.manifest,
        &fixture.ledger,
        &fixture.bodies,
        &fixture.claimed,
        Some(&fixture.devices),
    );
    let Ok(certificate) = issued else {
        return "COULD-NOT-LOOK";
    };
    let report = sufficiency_verify(
        &certificate,
        &fixture.manifest,
        &fixture.ledger,
        &fixture.bodies,
        Some(&fixture.devices),
    );
    match report.claim(ClaimId::ChainRoot) {
        Some(claim) if claim.verdict == ClaimVerdict::Pass => "PASS",
        _ => "COULD-NOT-LOOK",
    }
}
