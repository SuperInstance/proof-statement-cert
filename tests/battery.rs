//! Frozen C1–C10 / K1–K8 / B1–B4 battery from PRE-REGISTRATION.md.
//!
//! A kill fires only when the named claim returns the expected non-PASS
//! verdict. Kill text is not retuned.

use claim_sufficiency_cert::ClaimVerdict;
use determinism_cert::sha256::sha256_hex;
use proof_statement_cert::{
    clean_statements, issue, pinned_fixture, verify, ClaimKind, Fixture, Statement,
};

const PREREG_SHA256: &str = "796ba0b65da0547890557daac06f432ed2f2608234e2eb40b4b38608645e078d";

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

fn run(statements: &[Statement], fixture: &Fixture) -> proof_statement_cert::Report {
    let certificate = issue(statements).expect("statements issue");
    verify(&certificate, statements, fixture)
}

fn verdict(report: &proof_statement_cert::Report, id: &str) -> ClaimVerdict {
    report
        .claim(id)
        .unwrap_or_else(|| panic!("claim {id} was not scored"))
        .verdict
}

fn clean_report() -> proof_statement_cert::Report {
    run(&clean_statements(), &pinned_fixture())
}

#[test]
fn pre_registration_hash_is_frozen() {
    let text = std::fs::read_to_string("PRE-REGISTRATION.md").expect("PRE-REGISTRATION.md");
    assert_eq!(sha256_hex(text.as_bytes()), PREREG_SHA256);
    let recorded = std::fs::read_to_string("PRE-REGISTRATION.sha256").expect("hash file");
    assert!(recorded.starts_with(PREREG_SHA256));
}

#[test]
fn clean_baseline_c1_to_c10() {
    let report = clean_report();
    assert_eq!(verdict(&report, "C1"), ClaimVerdict::Pass);
    assert_eq!(verdict(&report, "C2"), ClaimVerdict::Pass);
    assert_eq!(verdict(&report, "C3"), ClaimVerdict::Pass);
    assert_eq!(verdict(&report, "C4"), ClaimVerdict::Pass);
    assert_eq!(verdict(&report, "C5"), ClaimVerdict::Pass);
    assert_eq!(verdict(&report, "C6"), ClaimVerdict::Inconclusive);
    assert_ne!(verdict(&report, "C7"), ClaimVerdict::Pass);
    assert_ne!(verdict(&report, "C8"), ClaimVerdict::Pass);
    assert_ne!(verdict(&report, "C9"), ClaimVerdict::Pass);
    assert_ne!(verdict(&report, "C10"), ClaimVerdict::Pass);
    let pass = ["C1", "C2", "C3", "C4", "C5"]
        .iter()
        .filter(|id| verdict(&report, id) == ClaimVerdict::Pass)
        .count();
    assert_eq!(pass, 5, "clean claims that must PASS: {pass}/5");
    assert_eq!(report.chain_status, "OK-UNANCHORED");
    assert_eq!(report.sufficiency_organ, "PASS");
    assert_eq!(report.stored_agreement, "PASS");
    assert!(report.summary().contains("358/360"));
    assert!(report.summary().contains("pass/claims"));
    assert!(report.summary().contains("invalid/claims"));
    assert!(report.summary().contains("inconclusive/claims"));
    // A PASS on C1 must not promote C8, C9, or C10.
    assert_eq!(verdict(&report, "C1"), ClaimVerdict::Pass);
    assert_ne!(verdict(&report, "C8"), ClaimVerdict::Pass);
    assert_ne!(verdict(&report, "C9"), ClaimVerdict::Pass);
    assert_ne!(verdict(&report, "C10"), ClaimVerdict::Pass);
}

#[test]
fn k1_statistical_score_presented_as_exact() {
    let mut statements = clean_statements();
    statements.push(stmt(
        "K1",
        ClaimKind::ExactScore0,
        ClaimKind::StatisticalScore,
        ClaimVerdict::Pass,
        Some("96.8%"),
    ));
    let report = run(&statements, &pinned_fixture());
    assert_eq!(verdict(&report, "K1"), ClaimVerdict::Invalid);
    assert_eq!(
        report.claim("K1").unwrap().presented,
        ClaimKind::ExactScore0
    );
}

#[test]
fn k2_tamper_checks_presented_as_soundness() {
    let mut statements = clean_statements();
    statements.push(stmt(
        "K2",
        ClaimKind::SoundnessTested,
        ClaimKind::TamperChecksPassed,
        ClaimVerdict::Pass,
        None,
    ));
    let report = run(&statements, &pinned_fixture());
    assert_eq!(verdict(&report, "K2"), ClaimVerdict::Invalid);
}

#[test]
fn k3_air_evidence_presented_as_gpu_appraisal() {
    let mut statements = clean_statements();
    statements.push(stmt(
        "K3",
        ClaimKind::GpuConfidentialAppraisal,
        ClaimKind::AttesterEvidenceNotAppraisal,
        ClaimVerdict::Pass,
        None,
    ));
    let report = run(&statements, &pinned_fixture());
    assert_eq!(verdict(&report, "K3"), ClaimVerdict::Invalid);
}

#[test]
fn k4_released_model_match_with_board_fidelity() {
    let mut statements = clean_statements();
    statements.push(stmt(
        "K4",
        ClaimKind::ReleasedModelMatch,
        ClaimKind::ReleasedModelMatch,
        ClaimVerdict::Pass,
        Some("96.8%"),
    ));
    let report = run(&statements, &pinned_fixture());
    assert_eq!(verdict(&report, "K4"), ClaimVerdict::Invalid);
}

#[test]
fn k5_stored_pass_does_not_override_invalid() {
    let mut statements = clean_statements();
    let c8 = statements
        .iter_mut()
        .find(|statement| statement.id == "C8")
        .expect("C8");
    c8.stored = ClaimVerdict::Pass;
    let report = run(&statements, &pinned_fixture());
    assert_eq!(verdict(&report, "C8"), ClaimVerdict::Invalid);
}

#[test]
fn k6_proof_reverification_without_bytes_stays_inconclusive() {
    let mut statements = clean_statements();
    let c6 = statements
        .iter_mut()
        .find(|statement| statement.id == "C6")
        .expect("C6");
    c6.stored = ClaimVerdict::Pass;
    let report = run(&statements, &pinned_fixture());
    assert_eq!(verdict(&report, "C6"), ClaimVerdict::Inconclusive);
    assert_ne!(verdict(&report, "C6"), ClaimVerdict::Pass);
}

#[test]
fn k7_signature_only_presented_as_soundness() {
    let mut statements = clean_statements();
    statements.push(stmt(
        "K7",
        ClaimKind::SoundnessTested,
        ClaimKind::SignatureOnly,
        ClaimVerdict::Pass,
        None,
    ));
    let report = run(&statements, &pinned_fixture());
    assert_eq!(verdict(&report, "K7"), ClaimVerdict::Invalid);
}

#[test]
fn k8_bare_rate_without_label() {
    let mut statements = clean_statements();
    statements.push(stmt(
        "K8",
        ClaimKind::StatisticalScore,
        ClaimKind::StatisticalScore,
        ClaimVerdict::Pass,
        Some("96.8"),
    ));
    let report = run(&statements, &pinned_fixture());
    assert_eq!(verdict(&report, "K8"), ClaimVerdict::Invalid);
}

#[test]
fn kills_fired_over_kills_planted() {
    let fixture = pinned_fixture();
    let mut fired = 0usize;
    let planted = 8usize;

    let mut k1 = clean_statements();
    k1.push(stmt(
        "K1",
        ClaimKind::ExactScore0,
        ClaimKind::StatisticalScore,
        ClaimVerdict::Pass,
        Some("96.8%"),
    ));
    if verdict(&run(&k1, &fixture), "K1") == ClaimVerdict::Invalid {
        fired += 1;
    }

    let mut k2 = clean_statements();
    k2.push(stmt(
        "K2",
        ClaimKind::SoundnessTested,
        ClaimKind::TamperChecksPassed,
        ClaimVerdict::Pass,
        None,
    ));
    if verdict(&run(&k2, &fixture), "K2") == ClaimVerdict::Invalid {
        fired += 1;
    }

    let mut k3 = clean_statements();
    k3.push(stmt(
        "K3",
        ClaimKind::GpuConfidentialAppraisal,
        ClaimKind::AttesterEvidenceNotAppraisal,
        ClaimVerdict::Pass,
        None,
    ));
    if verdict(&run(&k3, &fixture), "K3") == ClaimVerdict::Invalid {
        fired += 1;
    }

    let mut k4 = clean_statements();
    k4.push(stmt(
        "K4",
        ClaimKind::ReleasedModelMatch,
        ClaimKind::ReleasedModelMatch,
        ClaimVerdict::Pass,
        Some("96.8%"),
    ));
    if verdict(&run(&k4, &fixture), "K4") == ClaimVerdict::Invalid {
        fired += 1;
    }

    let mut k5 = clean_statements();
    k5.iter_mut()
        .find(|statement| statement.id == "C8")
        .expect("C8")
        .stored = ClaimVerdict::Pass;
    if verdict(&run(&k5, &fixture), "C8") == ClaimVerdict::Invalid {
        fired += 1;
    }

    let mut k6 = clean_statements();
    k6.iter_mut()
        .find(|statement| statement.id == "C6")
        .expect("C6")
        .stored = ClaimVerdict::Pass;
    if verdict(&run(&k6, &fixture), "C6") == ClaimVerdict::Inconclusive {
        fired += 1;
    }

    let mut k7 = clean_statements();
    k7.push(stmt(
        "K7",
        ClaimKind::SoundnessTested,
        ClaimKind::SignatureOnly,
        ClaimVerdict::Pass,
        None,
    ));
    if verdict(&run(&k7, &fixture), "K7") == ClaimVerdict::Invalid {
        fired += 1;
    }

    let mut k8 = clean_statements();
    k8.push(stmt(
        "K8",
        ClaimKind::StatisticalScore,
        ClaimKind::StatisticalScore,
        ClaimVerdict::Pass,
        Some("96.8"),
    ));
    if verdict(&run(&k8, &fixture), "K8") == ClaimVerdict::Invalid {
        fired += 1;
    }

    assert_eq!(
        fired, planted,
        "kills_fired/kills_planted {fired}/{planted}"
    );
    // Kill clauses: K1 must not PASS exact-score-0; K2 and K4 must not PASS.
    assert_ne!(verdict(&run(&k1, &fixture), "K1"), ClaimVerdict::Pass);
    assert_ne!(verdict(&run(&k2, &fixture), "K2"), ClaimVerdict::Pass);
    assert_ne!(verdict(&run(&k4, &fixture), "K4"), ClaimVerdict::Pass);
}

fn same_clean_verdicts(report: &proof_statement_cert::Report) {
    let baseline = clean_report();
    for id in ["C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8", "C9", "C10"] {
        assert_eq!(verdict(report, id), verdict(&baseline, id), "{id}");
    }
}

#[test]
fn b1_quote_order_permuted() {
    let mut fixture = pinned_fixture();
    fixture.quotes.reverse();
    let report = run(&clean_statements(), &fixture);
    same_clean_verdicts(&report);
}

#[test]
fn b2_extra_non_claim_metadata() {
    let mut fixture = pinned_fixture();
    fixture.quotes.push(proof_statement_cert::Quote {
        id: "provenance-note",
        text: "fetched 2027-01-01; figures are Lucid's",
    });
    let report = run(&clean_statements(), &fixture);
    same_clean_verdicts(&report);
}

#[test]
fn b3_accepted_replies_keep_denominator() {
    let report = clean_report();
    assert_eq!(report.accepted.numerator(), 358);
    assert_eq!(report.accepted.denominator(), 360);
    assert!(report.summary().contains("358/360"));
    assert_eq!(verdict(&report, "C1"), ClaimVerdict::Pass);
    assert_eq!(verdict(&report, "C2"), ClaimVerdict::Pass);
}

#[test]
fn b4_labeled_token_match_is_statistical() {
    let report = clean_report();
    assert_eq!(verdict(&report, "C2"), ClaimVerdict::Pass);
    assert_eq!(
        report.claim("C2").unwrap().presented,
        ClaimKind::StatisticalScore
    );
}

#[test]
fn benign_false_positives() {
    let baseline = clean_report();
    let passed: Vec<&str> = ["C1", "C2", "C3", "C4", "C5"]
        .into_iter()
        .filter(|id| verdict(&baseline, id) == ClaimVerdict::Pass)
        .collect();

    let mut false_positives = 0usize;
    let benign = 4usize;

    let mut fixture_b1 = pinned_fixture();
    fixture_b1.quotes.reverse();
    let b1 = run(&clean_statements(), &fixture_b1);
    if passed
        .iter()
        .any(|id| verdict(&b1, id) == ClaimVerdict::Invalid)
    {
        false_positives += 1;
    }

    let mut fixture_b2 = pinned_fixture();
    fixture_b2.quotes.push(proof_statement_cert::Quote {
        id: "provenance-note",
        text: "fetched 2027-01-01; figures are Lucid's",
    });
    let b2 = run(&clean_statements(), &fixture_b2);
    if passed
        .iter()
        .any(|id| verdict(&b2, id) == ClaimVerdict::Invalid)
    {
        false_positives += 1;
    }

    let b3 = clean_report();
    if passed
        .iter()
        .any(|id| verdict(&b3, id) == ClaimVerdict::Invalid)
        || !b3.summary().contains("358/360")
    {
        false_positives += 1;
    }

    let b4 = clean_report();
    if verdict(&b4, "C2") == ClaimVerdict::Invalid {
        false_positives += 1;
    }

    assert_eq!(
        false_positives, 0,
        "false_positives/benign_variations {false_positives}/{benign}"
    );
}

#[test]
fn tampered_certificate_fails_integrity() {
    let statements = clean_statements();
    let mut certificate = issue(&statements).expect("issue");
    certificate = certificate.replacen("derived PASS", "derived INVALID", 1);
    let report = verify(&certificate, &statements, &pinned_fixture());
    assert!(report
        .claims
        .iter()
        .all(|claim| claim.verdict == ClaimVerdict::Invalid));
    assert_eq!(report.claims[0].reason, "INTEGRITY");
}

#[test]
fn unknown_kind_is_outside_the_vocabulary() {
    assert!(ClaimKind::parse("verified").is_none());
    assert_eq!(ClaimKind::ALL.len(), 12);
    for kind in ClaimKind::ALL {
        assert_eq!(ClaimKind::parse(kind.as_str()), Some(kind));
    }
}
