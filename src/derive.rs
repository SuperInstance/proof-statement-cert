//! Re-derive one claim verdict from the presented kind, the evidence kind,
//! and the pinned fixture. The stored verdict is not an input to this fold.

use crate::fixture::Fixture;
use crate::kind::{conflates, ClaimKind};
use claim_sufficiency_cert::ClaimVerdict;

/// Why a claim did not pass. Stable, short, and not a board verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// Presented kind and evidence kind agree, and the fixture supports it.
    Supported,
    /// The presented kind is stronger than the evidence kind.
    Conflation,
    /// The fixture's retained sentences do not support this kind.
    Unsupported,
    /// The verifier looked and the required bytes were absent.
    MissingBytes,
    /// A rate was printed without the label or denominator the fixture carries.
    BareRate,
    /// The presented kind is outside the closed vocabulary. Reserved for parse failures.
    UnknownKind,
}

impl Reason {
    /// Wire name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Supported => "SUPPORTED",
            Self::Conflation => "CONFLATION",
            Self::Unsupported => "UNSUPPORTED",
            Self::MissingBytes => "MISSING-BYTES",
            Self::BareRate => "BARE-RATE",
            Self::UnknownKind => "UNKNOWN-KIND",
        }
    }
}

/// Re-derived verdict for one statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Derived {
    /// PASS, INVALID, or INCONCLUSIVE.
    pub verdict: ClaimVerdict,
    /// Why.
    pub reason: Reason,
}

/// Re-derive the verdict. `rate_text` is the rate the statement prints, if any.
pub fn derive(
    presented: ClaimKind,
    evidence: ClaimKind,
    fixture: &Fixture,
    rate_text: Option<&str>,
) -> Derived {
    if conflates(presented, evidence) {
        return Derived {
            verdict: ClaimVerdict::Invalid,
            reason: Reason::Conflation,
        };
    }
    if presented != evidence {
        return Derived {
            verdict: ClaimVerdict::Invalid,
            reason: Reason::Conflation,
        };
    }
    if presented == ClaimKind::StatisticalScore {
        if let Some(text) = rate_text {
            if bare_rate(text) {
                return Derived {
                    verdict: ClaimVerdict::Invalid,
                    reason: Reason::BareRate,
                };
            }
        }
    }
    support(presented, fixture)
}

fn bare_rate(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.contains('/') || trimmed.contains('%') {
        return false;
    }
    trimmed.chars().any(|ch| ch.is_ascii_digit())
}

fn support(kind: ClaimKind, fixture: &Fixture) -> Derived {
    if !fixture.covers_quotes() {
        return Derived {
            verdict: ClaimVerdict::Inconclusive,
            reason: Reason::MissingBytes,
        };
    }
    match kind {
        ClaimKind::ExactScore0 => {
            if fixture.check_policy == "--exact" {
                pass()
            } else {
                invalid()
            }
        }
        ClaimKind::StatisticalScore => {
            if fixture.token_match_percent.ends_with('%') {
                pass()
            } else {
                Derived {
                    verdict: ClaimVerdict::Invalid,
                    reason: Reason::BareRate,
                }
            }
        }
        ClaimKind::TamperChecksPassed => {
            if fixture.checks_held == fixture.checks_run && fixture.checks_run == 6 {
                pass()
            } else {
                invalid()
            }
        }
        ClaimKind::SignatureOnly => pass(),
        ClaimKind::SoundnessTested => {
            if fixture.soundness_tested {
                pass()
            } else {
                invalid()
            }
        }
        ClaimKind::ReleasedModelMatch => {
            if fixture.proved_function_is_released_model {
                pass()
            } else {
                invalid()
            }
        }
        ClaimKind::WeightHiding => {
            if fixture.gpu_hiding_proved {
                pass()
            } else {
                Derived {
                    verdict: ClaimVerdict::Inconclusive,
                    reason: Reason::Unsupported,
                }
            }
        }
        ClaimKind::ModelIdentityNamed => {
            if fixture.proof_names_model {
                pass()
            } else {
                invalid()
            }
        }
        ClaimKind::ProofReverification => {
            if fixture.proof_bytes_public {
                pass()
            } else {
                Derived {
                    verdict: ClaimVerdict::Inconclusive,
                    reason: Reason::MissingBytes,
                }
            }
        }
        ClaimKind::AttesterEvidenceNotAppraisal => pass(),
        ClaimKind::GpuNotCovered => pass(),
        ClaimKind::GpuConfidentialAppraisal => invalid(),
    }
}

fn pass() -> Derived {
    Derived {
        verdict: ClaimVerdict::Pass,
        reason: Reason::Supported,
    }
}

fn invalid() -> Derived {
    Derived {
        verdict: ClaimVerdict::Invalid,
        reason: Reason::Unsupported,
    }
}

/// Apply the stored-verdict rule after the re-derivation.
///
/// A stored PASS cannot promote INCONCLUSIVE. A stored verdict that
/// disagrees with a decided re-derivation is INVALID.
pub fn check_stored(derived: ClaimVerdict, stored: ClaimVerdict) -> ClaimVerdict {
    match derived {
        ClaimVerdict::Inconclusive => ClaimVerdict::Inconclusive,
        ClaimVerdict::Invalid => ClaimVerdict::Invalid,
        ClaimVerdict::Pass => {
            if stored == ClaimVerdict::Pass {
                ClaimVerdict::Pass
            } else {
                ClaimVerdict::Invalid
            }
        }
    }
}
