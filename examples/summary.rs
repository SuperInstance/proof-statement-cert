//! Issue the clean baseline, re-derive every claim, and print the two-number summary.

use proof_statement_cert::{clean_statements, issue, pinned_fixture, verify};

fn main() {
    let statements = clean_statements();
    let certificate = issue(&statements).expect("clean statements issue");
    let report = verify(&certificate, &statements, &pinned_fixture());
    println!("{}", report.summary());
    for claim in &report.claims {
        println!(
            "{} {} {}",
            claim.id,
            claim.presented.as_str(),
            claim.verdict.as_str()
        );
    }
}
