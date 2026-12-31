//! RFC-0.50-002: the `syscall-doc` subcheck's file-reading and printing half. The judgement is
//! `fjell_consistency_check::syscall_doc::evaluate`, in the library, where its tests are.

use fjell_consistency_check::syscall_doc::{Inputs, evaluate, evaluate_errors};
use std::process::ExitCode;

const NAME: &str = "syscall-doc";
const ABI: &str = "crates/fjell-abi/src/syscall.rs";
const REFERENCE: &str = "docs/src/api/syscalls.md";
const KERNEL_DOC: &str = "docs/src/external-design/kernel.md";
const WRAPPERS: &str = "crates/fjell-syscall/src/lib.rs";
const ERROR_RS: &str = "crates/fjell-abi/src/error.rs";

pub fn check() -> ExitCode {
    let Some(abi) = crate::read_file(NAME, ABI) else {
        return ExitCode::FAILURE;
    };
    let Some(reference) = crate::read_file(NAME, REFERENCE) else {
        return ExitCode::FAILURE;
    };
    let Some(kernel_doc) = crate::read_file(NAME, KERNEL_DOC) else {
        return ExitCode::FAILURE;
    };
    let Some(wrappers) = crate::read_file(NAME, WRAPPERS) else {
        return ExitCode::FAILURE;
    };
    // The error table (0.51), on the same page: `SysError` is the ABI's other enumerated surface, and it is held to the enum, value and all.
    let Some(error_rs) = crate::read_file(NAME, ERROR_RS) else {
        return ExitCode::FAILURE;
    };
    let errors = evaluate_errors(&error_rs, &[(REFERENCE, reference.as_str())]);
    match (
        evaluate(&Inputs {
            abi: &abi,
            reference: &reference,
            kernel_doc: &kernel_doc,
            wrappers: &wrappers,
        }),
        errors,
    ) {
        (Ok(r), Ok(e)) => {
            println!(
                "{NAME}: PASS ({} declared syscalls; {REFERENCE}: {} rows, each a variant with its own number and every variant named; {KERNEL_DOC}: \
                 {} group-table entries, every variant named; {} wrapper alias(es) resolved to the syscall they are listed under; {} wrapper name(s) in the \
                 page's third column exist. NOT checked: the prose around the tables, the columns *What it does* and *Needs*, the *Group* column's \
                 grouping, a wrapper's signature, and the service tables)",
                r.declared,
                r.reference_rows,
                r.kernel_entries,
                r.aliases_resolved,
                r.wrappers_checked
            );
            println!(
                "{NAME}: error codes -- {} `SysError` values, each present with its value in {REFERENCE}. NOT checked: the Meaning column",
                e.variants
            );
            ExitCode::SUCCESS
        }
        (a, b) => {
            eprintln!("{NAME}: FAIL");
            for p in a.err().into_iter().chain(b.err()).flatten() {
                eprintln!("  {p}");
            }
            ExitCode::FAILURE
        }
    }
}
