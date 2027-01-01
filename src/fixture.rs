//! Pinned FlashProve 2 board fixture.
//!
//! Figures are Lucid's published figures, fetched 2027-01-01. This crate
//! did not rerun the board and does not treat the figures as its own
//! measurements.

/// One retained quote. Order is not significant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quote {
    /// Stable quote id.
    pub id: &'static str,
    /// Quoted sentence or field, labeled as the source's.
    pub text: &'static str,
}

/// The pinned fixture.
#[derive(Clone, Debug)]
pub struct Fixture {
    /// System pin.
    pub system: &'static str,
    /// Upstream commit short name from the board.
    pub commit: &'static str,
    /// Checks held, numerator.
    pub checks_held: u32,
    /// Checks run, denominator.
    pub checks_run: u32,
    /// Claim-card check policy.
    pub check_policy: &'static str,
    /// Homepage token-match print.
    pub token_match_percent: &'static str,
    /// Accepted replies, numerator.
    pub accepted_num: u64,
    /// Accepted replies, denominator.
    pub accepted_den: u64,
    /// Whether proof bytes were public at fetch time.
    pub proof_bytes_public: bool,
    /// Whether the method page says soundness was tested.
    pub soundness_tested: bool,
    /// Whether the claim card says the proved function is the released model.
    pub proved_function_is_released_model: bool,
    /// Whether any proof names the committed model.
    pub proof_names_model: bool,
    /// Whether GPU prover hiding is proved, per the claim card.
    pub gpu_hiding_proved: bool,
    /// Retained quotes.
    pub quotes: Vec<Quote>,
}

/// The FlashProve 2 fixture used by the clean baseline and the kills.
pub fn pinned_fixture() -> Fixture {
    Fixture {
        system: "flashprove-2",
        commit: "c0b9013",
        checks_held: 6,
        checks_run: 6,
        check_policy: "--exact",
        token_match_percent: "96.8%",
        accepted_num: 358,
        accepted_den: 360,
        proof_bytes_public: false,
        soundness_tested: false,
        proved_function_is_released_model: false,
        proof_names_model: false,
        gpu_hiding_proved: false,
        quotes: vec![
            Quote {
                id: "readme-score",
                text: "Only a score of 0 is exact",
            },
            Quote {
                id: "scores-exact",
                text: "check.py --exact, which passes nothing less",
            },
            Quote {
                id: "card-policy",
                text: "The row checks with --exact",
            },
            Quote {
                id: "card-residual-model",
                text: "The proved function isn't the released model.",
            },
            Quote {
                id: "card-residual-name",
                text: "No proof says which model was committed.",
            },
            Quote {
                id: "card-hiding",
                text: "The GPU prover is built to hide, and that isn't proved.",
            },
            Quote {
                id: "standard-fake",
                text: "systems/fake (a keyed hash over the loaded weights) passes all six checks",
            },
            Quote {
                id: "method-soundness",
                text: "Soundness and weight secrecy are not tested",
            },
            Quote {
                id: "method-signature",
                text: "black-box tests cannot distinguish a cryptographic proof from a plain signature",
            },
            Quote {
                id: "board-token-match",
                text: "96.8% Token match",
            },
            Quote {
                id: "board-checks",
                text: "Passed, 6 of 6 checks passed",
            },
            Quote {
                id: "reproduce-bytes",
                text: "proof bytes are not yet public",
            },
            Quote {
                id: "air-evidence",
                text: "An AIR receipt is Attester-signed Evidence, not an appraisal verdict",
            },
            Quote {
                id: "air-gpu",
                text: "An AIR v1 receipt MUST NOT be presented as evidence that the accelerator was in a confidential-computing mode",
            },
        ],
    }
}

impl Fixture {
    /// True when every required quote id is present. Order may differ.
    pub fn covers_quotes(&self) -> bool {
        const NEED: [&str; 14] = [
            "readme-score",
            "scores-exact",
            "card-policy",
            "card-residual-model",
            "card-residual-name",
            "card-hiding",
            "standard-fake",
            "method-soundness",
            "method-signature",
            "board-token-match",
            "board-checks",
            "reproduce-bytes",
            "air-evidence",
            "air-gpu",
        ];
        NEED.iter()
            .all(|id| self.quotes.iter().any(|quote| quote.id == *id))
    }

    /// Accepted-reply pair printed with its denominator.
    pub fn accepted_pair(&self) -> String {
        format!("{}/{}", self.accepted_num, self.accepted_den)
    }
}
