//! # proof-statement-cert
//!
//! Classify the statement an inference-proof document presents, and refuse
//! to collapse a weaker claim kind into a stronger one.
//!
//! A statistical score is not an exact proof. Six tamper checks are not a
//! soundness test. An AIR receipt is Attester-signed Evidence, and it does
//! not appraise a GPU. The verifier re-derives each verdict from the
//! presented kind, the evidence kind, and the pinned fixture. The stored
//! verdict is checked and never trusted.
//!
//! This crate does not run a prover and does not decide that any board
//! proof is valid or invalid.
//!
//! ## Composition
//!
//! - `claim-sufficiency-cert` 0.1.0: PASS / INVALID / INCONCLUSIVE, and a
//!   composition check on that organ's own pinned fixture;
//! - `receipt-ledger` 0.1.0: one receipt per claim, OK-UNANCHORED without
//!   an anchor;
//! - `honest-core` 0.1.2: digest and closed refusals;
//! - `determinism-cert` 0.1.3: bitwise re-derivation of stored versus
//!   re-derived verdict bytes.
//!
//! ```rust
//! use proof_statement_cert::{clean_statements, issue, pinned_fixture, verify};
//! use claim_sufficiency_cert::ClaimVerdict;
//!
//! let statements = clean_statements();
//! let certificate = issue(&statements).expect("clean statements issue");
//! let report = verify(&certificate, &statements, &pinned_fixture());
//! assert_eq!(report.claim("C1").unwrap().verdict, ClaimVerdict::Pass);
//! assert_eq!(report.claim("C3").unwrap().verdict, ClaimVerdict::Pass);
//! assert_eq!(
//!     report.claim("C6").unwrap().verdict,
//!     ClaimVerdict::Inconclusive
//! );
//! assert!(report.summary().contains("358/360"));
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod certificate;
pub mod derive;
pub mod fixture;
pub mod kind;

pub use certificate::{clean_statements, issue, verify, ClaimReport, Report, Statement, SCHEMA};
pub use derive::{check_stored, derive, Derived, Reason};
pub use fixture::{pinned_fixture, Fixture, Quote};
pub use kind::{conflates, ClaimKind};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
