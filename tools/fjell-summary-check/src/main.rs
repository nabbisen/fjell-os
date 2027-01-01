//! `fjell-summary-check` — a command line for `fjell_fleet_sync::check_summary_consistency`: the numbers of one summary and of the one before it
//! in, the consistency errors out. **No program calls it**: the coordinator that the library was written for is not in the image set, and the only
//! callers of the library function are its own tests and this tool. It is a test and diagnostic entry point (RFC-v0.13-005 §3).
//!
//! Exit codes:
//!   0 — all checks passed
//!   1 — one or more consistency violations found
//!   2 — argument or input error: an argument that is not one of the options below, an option without a value, or a value that is not what it
//!       asks for. (Until RFC-0.57-012 nothing here could give 2: a value that did not parse was replaced by a default and the tool checked
//!       *that*, and an unknown argument was ignored.)

use fjell_fleet_sync::check_summary_consistency;
use std::process::ExitCode;

/// Everything the tool reads from its arguments.
#[derive(Debug, PartialEq)]
struct Config {
    seq: u64,
    epoch: u32,
    boot: u32,
    lifecycle: u8,
    prev_seq: u64,
    prev_epoch: u32,
    prev_boot: u32,
    prev_lifecycle: u8,
    bundle_digest: [u8; 32],
    known_bundles: Vec<[u8; 32]>,
}

/// What the arguments say, or the first thing wrong with them. `--help` is the caller's to look for first.
fn parse(args: &[String]) -> Result<Config, String> {
    let mut c = Config {
        seq: 1,
        epoch: 1,
        boot: 1,
        lifecycle: 4,
        prev_seq: 0,
        prev_epoch: 0,
        prev_boot: 0,
        prev_lifecycle: 0,
        bundle_digest: [0u8; 32],
        known_bundles: Vec::new(),
    };
    let mut seen: Vec<&str> = Vec::new();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let flag = flag.as_str();
        let known = [
            "--seq",
            "--epoch",
            "--boot",
            "--lifecycle",
            "--prev-seq",
            "--prev-epoch",
            "--prev-boot",
            "--prev-lifecycle",
            "--bundle-digest",
            "--known-bundle",
        ];
        if !known.contains(&flag) {
            return Err(format!(
                "`{flag}` is not an option of this tool (see --help)"
            ));
        }
        let Some(value) = it.next() else {
            return Err(format!("`{flag}` needs a value"));
        };
        if flag != "--known-bundle" {
            if seen.contains(&flag) {
                return Err(format!("`{flag}` is given twice"));
            }
            seen.push(flag);
        }
        let number = |what: &str| format!("`{flag} {value}`: `{value}` is not {what}");
        match flag {
            "--seq" => c.seq = value.parse().map_err(|_| number("a number"))?,
            "--epoch" => {
                c.epoch = value
                    .parse()
                    .map_err(|_| number("a number that fits 32 bits"))?
            }
            "--boot" => {
                c.boot = value
                    .parse()
                    .map_err(|_| number("a number that fits 32 bits"))?
            }
            "--lifecycle" => {
                c.lifecycle = value
                    .parse()
                    .map_err(|_| number("a number from 0 to 255"))?
            }
            "--prev-seq" => c.prev_seq = value.parse().map_err(|_| number("a number"))?,
            "--prev-epoch" => {
                c.prev_epoch = value
                    .parse()
                    .map_err(|_| number("a number that fits 32 bits"))?
            }
            "--prev-boot" => {
                c.prev_boot = value
                    .parse()
                    .map_err(|_| number("a number that fits 32 bits"))?
            }
            "--prev-lifecycle" => {
                c.prev_lifecycle = value
                    .parse()
                    .map_err(|_| number("a number from 0 to 255"))?
            }
            "--bundle-digest" => {
                c.bundle_digest = hex32(value).ok_or_else(|| number("64 hexadecimal digits"))?
            }
            "--known-bundle" => c
                .known_bundles
                .push(hex32(value).ok_or_else(|| number("64 hexadecimal digits"))?),
            _ => unreachable!("checked against `known` above"),
        }
    }
    Ok(c)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--help") {
        print_usage();
        return ExitCode::SUCCESS;
    }

    let c = match parse(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("summary-check: {e}");
            return ExitCode::from(2);
        }
    };

    let errors = check_summary_consistency(
        c.seq,
        c.epoch,
        c.boot,
        c.lifecycle,
        c.prev_seq,
        c.prev_epoch,
        c.prev_boot,
        c.prev_lifecycle,
        c.bundle_digest,
        &c.known_bundles,
    );

    if errors.is_empty() {
        println!("summary-check: PASS");
        return ExitCode::SUCCESS;
    }

    eprintln!("summary-check: FAIL — {} error(s):", errors.len());
    for e in &errors {
        eprintln!("  {:?}", e);
    }
    ExitCode::FAILURE
}

fn print_usage() {
    println!(
        "Usage: fjell-summary-check [options]   (exit 0: consistent, 1: violations, 2: bad arguments)"
    );
    println!("  --seq N            new sync_seq                        (default 1)");
    println!("  --epoch E          new key_epoch                       (default 1)");
    println!("  --boot B           new boot_count                      (default 1)");
    println!("  --lifecycle L      new bundle lifecycle (1-6)          (default 4)");
    println!("  --prev-seq N, --prev-epoch E, --prev-boot B, --prev-lifecycle L");
    println!("                     the values of the summary before    (default 0)");
    println!("  --bundle-digest X  hex32 bundle_digest                 (default all zero)");
    println!("  --known-bundle X   hex32 (repeatable) known bundle digests");
}

fn hex32(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 || !s.is_ascii() {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn hex32_reads_64_digits_and_nothing_else() {
        assert_eq!(hex32(&"ab".repeat(32)), Some([0xABu8; 32]));
        assert_eq!(hex32(&"ab".repeat(31)), None);
        assert_eq!(hex32(&"zz".repeat(32)), None);
        assert_eq!(
            hex32(&"é".repeat(32)),
            None,
            "non-ASCII of the right byte length is refused, not split mid-character"
        );
    }

    #[test]
    fn arguments_are_read_and_the_defaults_stand_where_none_is_given() {
        let c = parse(&a(&[])).unwrap();
        assert_eq!((c.seq, c.epoch, c.boot, c.lifecycle), (1, 1, 1, 4));
        let c = parse(&a(&[
            "--seq",
            "9",
            "--prev-seq",
            "8",
            "--known-bundle",
            &"ab".repeat(32),
            "--known-bundle",
            &"cd".repeat(32),
        ]))
        .unwrap();
        assert_eq!((c.seq, c.prev_seq), (9, 8));
        assert_eq!(c.known_bundles, vec![[0xABu8; 32], [0xCDu8; 32]]);
    }

    /// Each of these was **accepted**, and the tool checked something the reader did not ask for and said PASS.
    #[test]
    fn what_is_not_an_option_or_has_no_value_or_is_not_a_number_is_an_error() {
        for (bad, says) in [
            (a(&["--sequence", "5"]), "is not an option"),
            (a(&["5"]), "is not an option"),
            (a(&["--seq"]), "needs a value"),
            (a(&["--seq", "abc"]), "is not a number"),
            (a(&["--epoch", "99999999999"]), "32 bits"),
            (a(&["--lifecycle", "300"]), "0 to 255"),
            (a(&["--bundle-digest", "abcd"]), "64 hexadecimal digits"),
            (a(&["--known-bundle", "xyz"]), "64 hexadecimal digits"),
            (a(&["--seq", "1", "--seq", "2"]), "given twice"),
        ] {
            let e = parse(&bad).unwrap_err();
            assert!(e.contains(says), "{bad:?}: {e}");
        }
    }
}
