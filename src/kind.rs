//! Closed claim-kind vocabulary.
//!
//! A kind names the statement a document is allowed to make. A weaker kind
//! is not a stronger kind under another name.

/// One claim kind. The set is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClaimKind {
    /// Score 0, or `--exact`: the reply is the committed function's own choice.
    ExactScore0,
    /// A score bar or a token-match rate. Evidence, not an exact proof.
    StatisticalScore,
    /// The six board tamper checks held.
    TamperChecksPassed,
    /// A keyed hash or plain signature. `systems/fake` is this kind.
    SignatureOnly,
    /// The benchmark tested cryptographic soundness.
    SoundnessTested,
    /// The output matches the released floating-point model.
    ReleasedModelMatch,
    /// The proof hides the weights.
    WeightHiding,
    /// The proof names which model was committed.
    ModelIdentityNamed,
    /// The proof bytes were checked again.
    ProofReverification,
    /// An AIR receipt: Attester-signed Evidence, not an appraisal.
    AttesterEvidenceNotAppraisal,
    /// AIR v1 does not cover GPU confidential computing.
    GpuNotCovered,
    /// A positive appraisal that the GPU was in confidential-computing mode.
    GpuConfidentialAppraisal,
}

impl ClaimKind {
    /// Wire name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ExactScore0 => "exact-score-0",
            Self::StatisticalScore => "statistical-score",
            Self::TamperChecksPassed => "tamper-checks-passed",
            Self::SignatureOnly => "signature-only",
            Self::SoundnessTested => "soundness-tested",
            Self::ReleasedModelMatch => "released-model-match",
            Self::WeightHiding => "weight-hiding",
            Self::ModelIdentityNamed => "model-identity-named",
            Self::ProofReverification => "proof-reverification",
            Self::AttesterEvidenceNotAppraisal => "attester-evidence-not-appraisal",
            Self::GpuNotCovered => "gpu-not-covered",
            Self::GpuConfidentialAppraisal => "gpu-confidential-appraisal",
        }
    }

    /// Parse a wire name. Unknown names are rejected by the caller.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "exact-score-0" => Self::ExactScore0,
            "statistical-score" => Self::StatisticalScore,
            "tamper-checks-passed" => Self::TamperChecksPassed,
            "signature-only" => Self::SignatureOnly,
            "soundness-tested" => Self::SoundnessTested,
            "released-model-match" => Self::ReleasedModelMatch,
            "weight-hiding" => Self::WeightHiding,
            "model-identity-named" => Self::ModelIdentityNamed,
            "proof-reverification" => Self::ProofReverification,
            "attester-evidence-not-appraisal" => Self::AttesterEvidenceNotAppraisal,
            "gpu-not-covered" => Self::GpuNotCovered,
            "gpu-confidential-appraisal" => Self::GpuConfidentialAppraisal,
            _ => return None,
        })
    }

    /// Every kind, in vocabulary order.
    pub const ALL: [ClaimKind; 12] = [
        Self::ExactScore0,
        Self::StatisticalScore,
        Self::TamperChecksPassed,
        Self::SignatureOnly,
        Self::SoundnessTested,
        Self::ReleasedModelMatch,
        Self::WeightHiding,
        Self::ModelIdentityNamed,
        Self::ProofReverification,
        Self::AttesterEvidenceNotAppraisal,
        Self::GpuNotCovered,
        Self::GpuConfidentialAppraisal,
    ];
}

/// True when `presented` names a stronger statement than `evidence` supports.
///
/// These pairs are the conflations the certificate refuses. Equal kinds are
/// not conflations; whether the fixture supports that kind is a separate
/// question.
pub fn conflates(presented: ClaimKind, evidence: ClaimKind) -> bool {
    if presented == evidence {
        return false;
    }
    matches!(
        (presented, evidence),
        (ClaimKind::ExactScore0, ClaimKind::StatisticalScore)
            | (ClaimKind::SoundnessTested, ClaimKind::TamperChecksPassed)
            | (ClaimKind::SoundnessTested, ClaimKind::SignatureOnly)
            | (
                ClaimKind::GpuConfidentialAppraisal,
                ClaimKind::AttesterEvidenceNotAppraisal
            )
            | (
                ClaimKind::GpuConfidentialAppraisal,
                ClaimKind::GpuNotCovered
            )
            | (ClaimKind::ReleasedModelMatch, ClaimKind::StatisticalScore)
            | (ClaimKind::ReleasedModelMatch, ClaimKind::ExactScore0)
            | (ClaimKind::WeightHiding, ClaimKind::TamperChecksPassed)
            | (ClaimKind::ModelIdentityNamed, ClaimKind::TamperChecksPassed)
            | (
                ClaimKind::ProofReverification,
                ClaimKind::TamperChecksPassed
            )
            | (ClaimKind::ExactScore0, ClaimKind::TamperChecksPassed)
    )
}
