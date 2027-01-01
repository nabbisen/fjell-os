//! RFC-0.41-001: judging what `auditd` printed against what a test did.
//!
//! The audit tier cannot assert a property of the trail by substring alone. Two of
//! its claims need a value that only the run knows:
//!
//! * **A thing a test did must appear in the trail** (a lease it revoked, a record it
//!   caused), and sometimes **by a given moment** -- before a later line the test
//!   printed. That is [`judge_echoes`]. The "by a given moment" half is what makes a
//!   *lost wakeup* observable: a record `auditd` slept through is not missing from the
//!   log for good (the next append flushes it), it is merely *late*.
//! * **The trail accounts for every record**: each of the `count` records a test
//!   issued is either printed or declared lost in a gap notice, and the notices' counts
//!   are exactly the ones not printed. That is [`judge_accounted`]. A notice that
//!   always said "some records were lost" would fail it.
//!
//! Both read only the serial log. They are pure functions of text, so their own tests
//! run on the host (including a mutation control for each: the same input with one
//! thing wrong must be refused).

/// `spec` is `"<source prefix> => <template containing {}> [=> <bound prefix>]"`.
///
/// For **every** line containing `<source prefix>`, take the decimal number that
/// follows it, substitute it for `{}` in the template, and require a line containing
/// the result. With a bound, that line must come **before the first line containing
/// `<bound prefix>` that follows the source line**.
///
/// Returns a one-line account on success. Fails if no line carries the source prefix
/// (a check that matched nothing would pass anything).
pub fn judge_echoes(text: &str, spec: &str) -> Result<String, String> {
    let parts: Vec<&str> = spec.split(" => ").collect();
    if parts.len() < 2 || parts.len() > 3 || !parts[1].contains("{}") {
        return Err(format!(
            "bad expect_echoed `{spec}`: want `<source prefix> => <template with {{}}> [=> <bound prefix>]`"
        ));
    }
    let (source, template) = (parts[0], parts[1]);
    let bound = parts.get(2).copied();
    let lines: Vec<&str> = text.lines().collect();

    let mut checked = 0usize;
    for (i, line) in lines.iter().enumerate() {
        let Some(at) = line.find(source) else {
            continue;
        };
        let digits: String = line[at + source.len()..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if digits.is_empty() {
            return Err(format!(
                "line {} has `{source}` but no number after it: {line}",
                i + 1
            ));
        }
        let want = template.replace("{}", &digits);
        let found = lines.iter().position(|l| l.contains(&want));
        let limit = match bound {
            Some(b) => lines
                .iter()
                .enumerate()
                .skip(i + 1)
                .find(|(_, l)| l.contains(b))
                .map(|(j, _)| j),
            None => None,
        };
        match (found, limit, bound) {
            (None, _, _) => {
                return Err(format!(
                    "`{source}{digits}` (line {}) is never echoed: no line contains `{want}`",
                    i + 1
                ));
            }
            (Some(f), Some(b), _) if f >= b => {
                return Err(format!(
                    "`{source}{digits}` (line {}) is echoed too late: `{want}` is on line {}, \
                     after the bound `{}` on line {}",
                    i + 1,
                    f + 1,
                    bound.unwrap_or(""),
                    b + 1
                ));
            }
            (Some(_), None, Some(b)) => {
                return Err(format!(
                    "`{source}{digits}` (line {}) has no bound line `{b}` after it to be early against",
                    i + 1
                ));
            }
            _ => {}
        }
        checked += 1;
    }
    if checked == 0 {
        return Err(format!("no line contains `{source}`; nothing was checked"));
    }
    Ok(format!("{checked} echoed"))
}

/// `spec` is `"<begin prefix> => <end prefix> => <required text>"` (RFC-0.41-001 R11).
///
/// Requires at least one line containing `<required text>` **between** the first line
/// containing `<begin prefix>` and the first line containing `<end prefix>` after it.
/// Returns how many there were.
///
/// This is how the `audit` tier knows the lost-wakeup sweep still tests something. The
/// sweep passes when no record is slept through, which is also what it does when it
/// never reaches the window where one could be; `auditd` says `wait did not park` each
/// time `sys_audit_wait` took the guard's path, and this requires that to have happened
/// inside the sweep. It asserts that the test still tests, not a kernel property. A
/// begin or end line that is missing is an error, not a pass.
pub fn judge_observed(text: &str, spec: &str) -> Result<String, String> {
    let parts: Vec<&str> = spec.split(" => ").collect();
    if parts.len() != 3 {
        return Err(format!(
            "bad expect_observed `{spec}`: want `<begin prefix> => <end prefix> => <required text>`"
        ));
    }
    let (begin, end, wanted) = (parts[0], parts[1], parts[2]);
    let lines: Vec<&str> = text.lines().collect();
    let Some(b) = lines.iter().position(|l| l.contains(begin)) else {
        return Err(format!(
            "no line contains the begin marker `{begin}`; nothing was checked"
        ));
    };
    let Some(e) = lines
        .iter()
        .skip(b + 1)
        .position(|l| l.contains(end))
        .map(|j| b + 1 + j)
    else {
        return Err(format!(
            "no line containing the end marker `{end}` follows the begin marker (line {})",
            b + 1
        ));
    };
    let n = lines[b + 1..e]
        .iter()
        .filter(|l| l.contains(wanted))
        .count();
    if n == 0 {
        return Err(format!(
            "no line containing `{wanted}` between `{begin}` (line {}) and `{end}` (line {}): \
             the sweep never reached the path it exists to test",
            b + 1,
            e + 1
        ));
    }
    Ok(format!(
        "{n} observed between lines {} and {}",
        b + 1,
        e + 1
    ))
}

/// `spec` is `"<begin prefix> => <end prefix> => <present text> => <absent text>"` (RFC-0.57-012 D5): between the first line containing
/// `<begin prefix>` and the first line containing `<end prefix>` after it, **at least one line contains `<present text>` and no line
/// contains `<absent text>`**. Returns how many lines there were between.
///
/// This is how the `audit` tier asks for *nothing*: a lease that is revoked while nobody waits on it leaves `lease.revoked` and **no
/// `ipc.denied`** (it used to leave one, with the lease and the epoch where a slot and a call belong, beside every revocation). An absence
/// is only worth asking for next to a presence that proves the window saw the trail: a run that printed nothing between the two lines would
/// pass "no `ipc.denied` there" too, so `<present text>` is required, and a missing begin or end line is an error.
pub fn judge_between(text: &str, spec: &str) -> Result<String, String> {
    let parts: Vec<&str> = spec.split(" => ").collect();
    if parts.len() != 4 {
        return Err(format!(
            "bad expect_between `{spec}`: want `<begin prefix> => <end prefix> => <present text> => <absent text>`"
        ));
    }
    let (begin, end, present, absent) = (parts[0], parts[1], parts[2], parts[3]);
    if present.is_empty() || absent.is_empty() {
        return Err(format!(
            "bad expect_between `{spec}`: the present and the absent text must not be empty"
        ));
    }
    let lines: Vec<&str> = text.lines().collect();
    let Some(b) = lines.iter().position(|l| l.contains(begin)) else {
        return Err(format!(
            "no line contains the begin marker `{begin}`; nothing was checked"
        ));
    };
    let Some(e) = lines
        .iter()
        .skip(b + 1)
        .position(|l| l.contains(end))
        .map(|j| b + 1 + j)
    else {
        return Err(format!(
            "no line containing the end marker `{end}` follows the begin marker (line {})",
            b + 1
        ));
    };
    let between = &lines[b + 1..e];
    if let Some(j) = between.iter().position(|l| l.contains(absent)) {
        return Err(format!(
            "line {} contains `{absent}`, between `{begin}` (line {}) and `{end}` (line {}): {}",
            b + 2 + j,
            b + 1,
            e + 1,
            between[j]
        ));
    }
    if !between.iter().any(|l| l.contains(present)) {
        return Err(format!(
            "no line containing `{present}` between `{begin}` (line {}) and `{end}` (line {}): the window saw nothing, and an absence in it proves nothing",
            b + 1,
            e + 1
        ));
    }
    Ok(format!(
        "`{present}` present and `{absent}` absent in the {} lines between lines {} and {}",
        between.len(),
        b + 1,
        e + 1
    ))
}

/// `spec` is `"<line substring> => <number|null>"` (RFC-0.41-006 R1): every record line
/// containing the substring must carry `"task":` followed by a decimal number (`number`) or
/// by `null` (`null`), and by a `"tick":` number. At least one line must match.
///
/// This is how the `audit` tier knows the renderer prints what the kernel recorded: a
/// record about a task says which, and a record about no task says so rather than naming a
/// slot. Probe records are issued by `neg-test` after boot, so they must name a task and
/// carry a non-zero tick; the boot record must not.
pub fn judge_scoped(text: &str, spec: &str) -> Result<String, String> {
    let parts: Vec<&str> = spec.split(" => ").collect();
    if parts.len() != 2 || (parts[1] != "number" && parts[1] != "null") {
        return Err(format!(
            "bad expect_scoped `{spec}`: want `<line substring> => number` or `=> null`"
        ));
    }
    let (needle, want) = (parts[0], parts[1]);
    let mut n = 0usize;
    for (i, line) in text.lines().enumerate() {
        if !line.starts_with(r#"{"seq":"#) || !line.contains(needle) {
            continue;
        }
        let Some(at) = line.find(r#""task":"#) else {
            return Err(format!("line {} has no \"task\" field: {line}", i + 1));
        };
        let rest = &line[at + 7..];
        let is_null = rest.starts_with("null");
        let is_num = rest.chars().next().is_some_and(|c| c.is_ascii_digit());
        if (want == "null" && !is_null) || (want == "number" && !is_num) {
            return Err(format!("line {} should have task {want}: {line}", i + 1));
        }
        let tick = number_after(line, r#""tick":"#);
        match (want, tick) {
            (_, None) => return Err(format!("line {} has no \"tick\" field: {line}", i + 1)),
            ("number", Some(0)) => {
                return Err(format!("line {} has tick 0 after boot: {line}", i + 1));
            }
            _ => {}
        }
        n += 1;
    }
    if n == 0 {
        return Err(format!(
            "no record line contains `{needle}`; nothing was checked"
        ));
    }
    Ok(format!("{n} record(s) with task {want}"))
}

/// The number following `key=` in `line`.
fn number_after(line: &str, key: &str) -> Option<u64> {
    let at = line.find(key)? + key.len();
    let digits: String = line[at..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

/// `spec` is `"<begin prefix> => <end prefix> => noise<=N"`. A test prints the begin line just
/// before it issues a burst of probe records, and the end line just after:
/// `... count=<B> base=<N>`, the probes being the unknown-syscall numbers `N .. N+B`.
/// Each produces one audit record whose `arg0` is its number.
///
/// Requires **`printed + dropped == B + noise`** with `0 <= noise <= N`, where `printed`
/// is the number of distinct probe numbers `auditd` printed as records and `dropped` is
/// the sum of the `dropped` of every gap notice **after the begin line** -- and
/// **`dropped > 0`**, so a burst too small to overflow the ring cannot pass for a test
/// of the loss report.
///
/// **Why a tolerance, and why it is bounded.** A gap notice counts every record the
/// ring dropped while it was full, not only the probes, and a system that is still
/// finishing starting does not stop appending for the burst: here `init`'s exit
/// (`task.exit`) is appended inside the window, and it is dropped with the probes. That
/// is a real dropped record, correctly counted, and not the burst's. `N` is the number
/// of such unrelated records the test allows for. It is small on purpose: a count that
/// was wrong by a record or two in the *low* direction is refused outright (`noise`
/// cannot be negative), and one that reported the wrong quantity -- records printed,
/// a cumulative total, a constant -- is off by hundreds.
///
/// Only notices after the begin line count: the ring may also have overflowed during
/// boot, long before the burst, and that loss is real and also reported, but it is not
/// this burst's. (The test settles first, so `auditd` has printed everything queued
/// before the begin line, and boot-time notices precede it.)
pub fn judge_accounted(text: &str, spec: &str) -> Result<String, String> {
    let bad = || {
        format!("bad expect_accounted `{spec}`: want `<begin prefix> => <end prefix> => noise<=N`")
    };
    let parts: Vec<&str> = spec.split(" => ").collect();
    if parts.len() != 3 {
        return Err(bad());
    }
    let (begin, prefix) = (parts[0], parts[1]);
    let allow: u64 = parts[2]
        .strip_prefix("noise<=")
        .and_then(|n| n.parse().ok())
        .ok_or_else(bad)?;
    let begin_at = text
        .lines()
        .position(|l| l.contains(begin))
        .ok_or_else(|| format!("no line contains the begin marker `{begin}`"))?;
    let line = text
        .lines()
        .skip(begin_at)
        .find(|l| l.contains(prefix))
        .ok_or_else(|| format!("no line contains `{prefix}` after `{begin}`"))?;
    let count = number_after(line, "count=").ok_or_else(|| format!("no `count=` in: {line}"))?;
    let base = number_after(line, "base=").ok_or_else(|| format!("no `base=` in: {line}"))?;

    let mut seen = std::collections::BTreeSet::new();
    let mut dropped: u64 = 0;
    // The seq of the last record line printed so far: where each gap notice must sit.
    let mut last_seq: Option<u64> = None;
    // The burst probe the last record line was, if it was one.
    let mut last_probe: Option<u64> = None;
    // After a notice that claims probes were lost: the probe printed just before it.
    let mut before_gap: Option<u64> = None;
    let kind_key = r#""kind":"unknown_syscall","arg0":"#;
    let gap_key = r#"{"gap":{"dropped":"#;
    let after_key = r#""after_seq":"#;
    for (n, l) in text.lines().enumerate() {
        if let Some(rest) = l.strip_prefix(r#"{"seq":"#) {
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            last_seq = digits.parse().ok();
            // Is this record a probe of the burst?
            last_probe = l.find(kind_key).and_then(|at| {
                l[at + kind_key.len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse::<u64>()
                    .ok()
                    .filter(|v| *v >= base && *v < base + count)
            });
            if let Some(v) = last_probe {
                seen.insert(v);
                // Probes dropped inside a notice leave a hole in the numbering: the
                // probe after the notice cannot be the very next number.
                if n > begin_at {
                    if let Some(p) = before_gap.take() {
                        if v < p + 2 {
                            return Err(format!(
                                "a gap notice is misplaced: probes {p} and {v} are consecutive \
                                 on either side of a notice that claims probes were lost"
                            ));
                        }
                    }
                }
            }
        } else if n >= begin_at {
            if let Some(at) = l.find(gap_key) {
                let digits: String = l[at + gap_key.len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                let d = digits
                    .parse::<u64>()
                    .map_err(|_| format!("bad gap line: {l}"))?;
                dropped += d;
                // Placement 1: the notice follows the record it says the loss came after.
                let after = l.find(after_key).and_then(|a| {
                    l[a + after_key.len()..]
                        .chars()
                        .take_while(|c| c.is_ascii_digit())
                        .collect::<String>()
                        .parse::<u64>()
                        .ok()
                });
                if let Some(after) = after {
                    if last_seq != Some(after) {
                        return Err(format!(
                            "a gap notice is misplaced: it says the loss came after seq {after} \
                             but the last record printed before it is seq {last_seq:?}: {l}"
                        ));
                    }
                }
                // Placement 2, independent of what the notice says: the ring drops the
                // newest, so what is lost is what the burst appended after the ring was
                // full -- the notice must follow the last probe the ring kept.
                if d > allow {
                    if last_probe.is_none() {
                        return Err(format!(
                            "a gap notice is misplaced: it claims {d} lost but the record \
                             before it is not a probe of the burst: {l}"
                        ));
                    }
                    before_gap = last_probe;
                }
            }
        }
    }
    let printed = seen.len() as u64;
    if dropped == 0 {
        return Err(format!(
            "the burst of {count} probes produced no gap notice (printed {printed}): \
             it did not overflow the ring, so it tests nothing about the loss report"
        ));
    }
    // `dropped` must cover every probe that was not printed, and may exceed it only by
    // unrelated records dropped in the same window.
    let missing = count.saturating_sub(printed);
    if dropped < missing || dropped - missing > allow {
        return Err(format!(
            "the trail does not account for the burst: issued {count}, printed {printed} \
             (so {missing} probes missing), gap notices claim {dropped} lost -- \
             {} unrelated record(s) dropped, allowed 0..={allow}",
            dropped as i64 - missing as i64
        ));
    }
    Ok(format!(
        "issued {count} = printed {printed} + lost {missing}; the notices claim {dropped} \
         ({} other task(s)' records dropped in the window, allowed {allow})",
        dropped - missing
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "\
neg-test: audit probe nr=100\n\
{\"seq\":9,\"kind\":\"unknown_syscall\",\"arg0\":100,\"arg1\":0,\"result\":-1}\n\
neg-test: audit settled\n\
neg-test: audit probe nr=101\n\
{\"seq\":10,\"kind\":\"unknown_syscall\",\"arg0\":101,\"arg1\":0,\"result\":-1}\n\
neg-test: audit settled\n";

    const SPEC: &str = "neg-test: audit probe nr= => \"kind\":\"unknown_syscall\",\"arg0\":{}, => neg-test: audit settled";

    #[test]
    fn every_probe_echoed_before_its_bound_passes() {
        assert_eq!(judge_echoes(GOOD, SPEC), Ok("2 echoed".to_string()));
    }

    /// The mutation control: the second record arrives only AFTER the bound -- a
    /// record the consumer slept through, flushed late. It must be refused.
    #[test]
    fn a_record_that_arrives_after_its_bound_is_refused() {
        let late = "\
neg-test: audit probe nr=100\n\
{\"seq\":9,\"kind\":\"unknown_syscall\",\"arg0\":100,\"arg1\":0,\"result\":-1}\n\
neg-test: audit settled\n\
neg-test: audit probe nr=101\n\
neg-test: audit settled\n\
{\"seq\":10,\"kind\":\"unknown_syscall\",\"arg0\":101,\"arg1\":0,\"result\":-1}\n";
        let e = judge_echoes(late, SPEC).unwrap_err();
        assert!(e.contains("too late"), "{e}");
        assert!(e.contains("101"), "{e}");
    }

    #[test]
    fn a_record_that_never_arrives_is_refused() {
        let missing = "neg-test: audit probe nr=100\nneg-test: audit settled\n";
        assert!(
            judge_echoes(missing, SPEC)
                .unwrap_err()
                .contains("never echoed")
        );
    }

    #[test]
    fn matching_nothing_is_not_a_pass() {
        let e = judge_echoes("unrelated\n", SPEC).unwrap_err();
        assert!(e.contains("nothing was checked"), "{e}");
    }

    #[test]
    fn a_missing_bound_line_is_refused_rather_than_ignored() {
        let no_bound =
            "neg-test: audit probe nr=100\n{\"kind\":\"unknown_syscall\",\"arg0\":100,}\n";
        // The echo exists, but the spec asked for it to be early against a bound.
        let e = judge_echoes(no_bound, SPEC).unwrap_err();
        assert!(e.contains("no bound line"), "{e}");
    }

    #[test]
    fn without_a_bound_presence_is_enough() {
        let spec = "lease arg0= => \"kind\":\"lease.revoked\",\"arg0\":{},";
        let log = "{\"seq\":1,\"kind\":\"lease.revoked\",\"arg0\":7,\"arg1\":2}\nlease arg0=7\n";
        assert!(judge_echoes(log, spec).is_ok());
        // 7 is echoed, 8 is not.
        assert!(judge_echoes(&format!("{log}lease arg0=8\n"), spec).is_err());
    }

    #[test]
    fn a_malformed_spec_is_rejected() {
        assert!(judge_echoes("x", "only one part").is_err());
        assert!(judge_echoes("x", "a => no placeholder").is_err());
    }

    // ── judge_accounted ──────────────────────────────────────────────────────

    const BSPEC: &str = "burst begins => audit burst: => noise<=0";

    fn burst_log(printed: &[u64], gaps: &[u64], count: u64, base: u64) -> String {
        let mut s = String::from("neg-test: audit burst begins\n");
        s.push_str(&format!(
            "neg-test: audit burst: count={count} base={base}\n"
        ));
        for n in printed {
            s.push_str(&format!(
                "{{\"seq\":{n},\"kind\":\"unknown_syscall\",\"arg0\":{n},\"arg1\":0,\"result\":-1}}\n"
            ));
        }
        // A notice sits right after the last record printed, and names it.
        let after = printed.last().copied().unwrap_or(0);
        for d in gaps {
            s.push_str(&format!(
                "{{\"gap\":{{\"dropped\":{d},\"after_seq\":{after}}}}}\n"
            ));
        }
        s
    }

    #[test]
    fn printed_plus_lost_equals_issued_passes() {
        // 10 probes 100..110: 6 printed, notices claim 3 + 1 = 4 lost.
        let log = burst_log(&[100, 101, 102, 103, 104, 105], &[3, 1], 10, 100);
        assert!(judge_accounted(&log, BSPEC).is_ok());
    }

    /// A notice that overstates, and one that understates, are both refused: the
    /// count is checked, not the presence of a notice.
    #[test]
    fn a_wrong_count_is_refused_in_either_direction() {
        let over = burst_log(&[100, 101, 102, 103, 104, 105], &[5], 10, 100);
        let under = burst_log(&[100, 101, 102, 103, 104, 105], &[2], 10, 100);
        assert!(
            judge_accounted(&over, BSPEC)
                .unwrap_err()
                .contains("does not account")
        );
        assert!(
            judge_accounted(&under, BSPEC)
                .unwrap_err()
                .contains("does not account")
        );
    }

    #[test]
    fn a_burst_with_no_gap_notice_tests_nothing() {
        let log = burst_log(&[100, 101, 102], &[], 3, 100);
        let e = judge_accounted(&log, BSPEC).unwrap_err();
        assert!(e.contains("no gap notice"), "{e}");
    }

    #[test]
    fn probes_outside_the_burst_range_and_repeats_are_not_counted() {
        // 99 and 110 are outside 100..110; 100 printed twice counts once.
        let log = burst_log(&[110, 99, 100, 100, 101], &[8], 10, 100);
        assert!(judge_accounted(&log, BSPEC).is_ok());
    }
}

#[cfg(test)]
mod boot_noise_tests {
    use super::*;

    /// A gap notice printed BEFORE the begin line is the boot's own loss, not the
    /// burst's, and must not be counted against it -- the failure this was written
    /// for: the first version summed every notice in the log (1383 against 278).
    #[test]
    fn a_notice_from_before_the_burst_is_not_counted() {
        let log = "\
{\"gap\":{\"dropped\":1105,\"after_seq\":255}}\n\
neg-test: audit burst begins\n\
neg-test: audit burst: count=10 base=100\n\
{\"seq\":1,\"kind\":\"unknown_syscall\",\"arg0\":100,\"arg1\":0,\"result\":-1}\n\
{\"gap\":{\"dropped\":9,\"after_seq\":1}}\n";
        assert!(judge_accounted(log, "burst begins => audit burst: => noise<=0").is_ok());
    }

    #[test]
    fn a_missing_begin_marker_is_refused() {
        let e = judge_accounted(
            "neg-test: audit burst: count=1 base=1\n",
            "burst begins => audit burst: => noise<=0",
        )
        .unwrap_err();
        assert!(e.contains("begin marker"), "{e}");
    }
}

#[cfg(test)]
mod tolerance_tests {
    use super::*;

    fn log(printed: &[u64], gap: u64) -> String {
        let mut s = String::from(
            "neg-test: audit burst begins\nneg-test: audit burst: count=10 base=100\n",
        );
        for n in printed {
            s.push_str(&format!(
                "{{\"seq\":{n},\"kind\":\"unknown_syscall\",\"arg0\":{n},\"arg1\":0,\"result\":-1}}\n"
            ));
        }
        let after = printed.last().copied().unwrap_or(0);
        s.push_str(&format!(
            "{{\"gap\":{{\"dropped\":{gap},\"after_seq\":{after}}}}}\n"
        ));
        s
    }
    const SPEC1: &str = "burst begins => audit burst: => noise<=1";
    const SPEC0: &str = "burst begins => audit burst: => noise<=0";

    #[test]
    fn one_unrelated_dropped_record_is_allowed_when_the_test_says_so() {
        // 6 printed, 4 probes missing, notices claim 5: one other record was dropped.
        let l = log(&[100, 101, 102, 103, 104, 105], 5);
        assert!(judge_accounted(&l, SPEC1).is_ok());
        assert!(judge_accounted(&l, SPEC0).is_err());
    }

    #[test]
    fn a_count_that_is_too_high_by_more_than_the_allowance_is_refused() {
        assert!(judge_accounted(&log(&[100, 101, 102, 103, 104, 105], 6), SPEC1).is_err());
    }

    /// Low is never allowed: a notice that under-reports hides a lost record.
    #[test]
    fn a_count_that_is_too_low_is_refused_whatever_the_allowance() {
        let l = log(&[100, 101, 102, 103, 104, 105], 3);
        assert!(judge_accounted(&l, "burst begins => audit burst: => noise<=9").is_err());
    }

    #[test]
    fn a_malformed_spec_is_rejected() {
        assert!(judge_accounted("x", "a => b").is_err());
        assert!(judge_accounted("x", "a => b => noise<=x").is_err());
    }
}

#[cfg(test)]
mod placement_tests {
    use super::*;

    const SPEC: &str = "burst begins => audit burst: => noise<=0";

    fn log(after_seq: u64) -> String {
        format!(
            "neg-test: audit burst begins\n\
             neg-test: audit burst: count=3 base=100\n\
             {{\"seq\":7,\"kind\":\"unknown_syscall\",\"arg0\":100,\"arg1\":0,\"result\":-1}}\n\
             {{\"seq\":8,\"kind\":\"unknown_syscall\",\"arg0\":101,\"arg1\":0,\"result\":-1}}\n\
             {{\"gap\":{{\"dropped\":1,\"after_seq\":{after_seq}}}}}\n"
        )
    }

    #[test]
    fn a_notice_right_after_the_record_it_names_passes() {
        assert!(judge_accounted(&log(8), SPEC).is_ok());
    }

    /// The mutation control: the same log with the notice naming a different record.
    #[test]
    fn a_notice_naming_the_wrong_record_is_refused() {
        let e = judge_accounted(&log(7), SPEC).unwrap_err();
        assert!(e.contains("misplaced"), "{e}");
    }
}

#[cfg(test)]
mod hole_tests {
    use super::*;

    const SPEC: &str = "burst begins => audit burst: => noise<=0";

    fn rec(seq: u64, kind: &str, arg0: u64) -> String {
        format!("{{\"seq\":{seq},\"kind\":\"{kind}\",\"arg0\":{arg0},\"arg1\":0,\"result\":0}}\n")
    }

    fn head() -> String {
        "neg-test: audit burst begins\nneg-test: audit burst: count=10 base=100\n".to_string()
    }

    /// Probes 100,101,102 kept; 103..=109 lost; the notice sits after 102 and the
    /// numbering jumps across it, as it must.
    #[test]
    fn a_correct_trail_with_a_hole_passes() {
        let mut l = head();
        for (i, n) in [100u64, 101, 102].iter().enumerate() {
            l.push_str(&rec(i as u64 + 1, "unknown_syscall", *n));
        }
        l.push_str("{\"gap\":{\"dropped\":7,\"after_seq\":3}}\n");
        assert!(judge_accounted(&l, SPEC).is_ok());
    }

    /// The control for the misplacement the scratch run could not see from the
    /// notice alone: the notice is printed one record early, so the last kept probe
    /// appears AFTER it and the probe numbers are consecutive across it.
    #[test]
    fn a_notice_one_record_early_is_refused() {
        let mut l = head();
        l.push_str(&rec(1, "unknown_syscall", 100));
        l.push_str(&rec(2, "unknown_syscall", 101));
        l.push_str("{\"gap\":{\"dropped\":7,\"after_seq\":2}}\n");
        l.push_str(&rec(3, "unknown_syscall", 102));
        let e = judge_accounted(&l, SPEC).unwrap_err();
        assert!(e.contains("consecutive"), "{e}");
    }

    /// And one record late: the notice follows an unrelated record, not the last probe.
    #[test]
    fn a_notice_after_an_unrelated_record_is_refused() {
        let mut l = head();
        l.push_str(&rec(1, "unknown_syscall", 100));
        l.push_str(&rec(2, "unknown_syscall", 101));
        l.push_str(&rec(3, "cap.copy", 0));
        l.push_str("{\"gap\":{\"dropped\":8,\"after_seq\":3}}\n");
        let e = judge_accounted(&l, SPEC).unwrap_err();
        assert!(e.contains("not a probe"), "{e}");
    }
}

#[cfg(test)]
mod observed_tests {
    use super::*;

    const SPEC: &str = "sweep begins => sweep ends => wait did not park";

    #[test]
    fn a_line_inside_the_sweep_is_observed() {
        let log = "x\nsweep begins\nprobe\nauditd: wait did not park\nprobe\nsweep ends\n";
        assert_eq!(
            judge_observed(log, SPEC),
            Ok("1 observed between lines 2 and 6".to_string())
        );
    }

    #[test]
    fn a_sweep_that_never_reaches_the_path_is_refused() {
        let log = "sweep begins\nprobe\nprobe\nsweep ends\n";
        assert!(
            judge_observed(log, SPEC)
                .unwrap_err()
                .contains("never reached")
        );
    }

    #[test]
    fn a_line_outside_the_sweep_does_not_count() {
        let before = "auditd: wait did not park\nsweep begins\nsweep ends\n";
        let after = "sweep begins\nsweep ends\nauditd: wait did not park\n";
        assert!(judge_observed(before, SPEC).is_err());
        assert!(judge_observed(after, SPEC).is_err());
    }

    #[test]
    fn a_missing_begin_or_end_marker_is_refused_not_passed() {
        assert!(judge_observed("auditd: wait did not park\n", SPEC).is_err());
        assert!(judge_observed("sweep begins\nauditd: wait did not park\n", SPEC).is_err());
    }

    #[test]
    fn a_malformed_spec_is_rejected() {
        assert!(judge_observed("x", "a => b").is_err());
    }
}

#[cfg(test)]
mod scoped_tests {
    use super::*;

    fn rec(kind: &str, task: &str, tick: u64) -> String {
        format!(
            "{{\"seq\":1,\"kind\":\"{kind}\",\"arg0\":0,\"arg1\":0,\"result\":0,\"task\":{task},\"tick\":{tick}}}\n"
        )
    }

    #[test]
    fn a_probe_naming_its_task_with_a_tick_passes() {
        let log = rec("unknown_syscall", "7", 322985);
        assert!(judge_scoped(&log, r#""kind":"unknown_syscall" => number"#).is_ok());
    }

    #[test]
    fn a_record_that_names_no_task_is_refused_where_one_is_required() {
        let log = rec("unknown_syscall", "null", 5);
        assert!(judge_scoped(&log, r#""kind":"unknown_syscall" => number"#).is_err());
    }

    #[test]
    fn a_tick_of_zero_after_boot_is_refused() {
        let log = rec("unknown_syscall", "7", 0);
        assert!(judge_scoped(&log, r#""kind":"unknown_syscall" => number"#).is_err());
    }

    #[test]
    fn a_record_about_no_task_must_say_null_and_not_a_slot() {
        assert!(judge_scoped(&rec("boot", "null", 0), r#""kind":"boot" => null"#).is_ok());
        assert!(judge_scoped(&rec("boot", "65535", 0), r#""kind":"boot" => null"#).is_err());
    }

    #[test]
    fn a_record_without_the_fields_is_refused() {
        let old = "{\"seq\":1,\"kind\":\"boot\",\"arg0\":0,\"arg1\":0,\"result\":0}\n";
        assert!(judge_scoped(old, r#""kind":"boot" => null"#).is_err());
    }

    #[test]
    fn matching_nothing_is_not_a_pass_and_a_bad_spec_is_rejected() {
        assert!(judge_scoped("x\n", r#""kind":"boot" => null"#).is_err());
        assert!(judge_scoped("x", "a => b").is_err());
        assert!(judge_scoped("x", "only").is_err());
    }
}

#[cfg(test)]
mod between_tests {
    use super::*;

    const SPEC: &str = "quiet begins => quiet ends => lease.revoked => ipc.denied";

    #[test]
    fn a_window_with_the_presence_and_without_the_absence_passes() {
        let log = "x\nquiet begins\nkind lease.revoked\nquiet ends\nkind ipc.denied\n";
        assert!(
            judge_between(log, SPEC).is_ok(),
            "an ipc.denied outside the window does not count"
        );
    }

    #[test]
    fn the_absent_text_inside_the_window_fails_and_says_which_line() {
        let log = "quiet begins\nkind lease.revoked\nkind ipc.denied arg0 3\nquiet ends\n";
        let e = judge_between(log, SPEC).unwrap_err();
        assert!(e.contains("line 3") && e.contains("ipc.denied"), "{e}");
    }

    #[test]
    fn an_empty_window_proves_nothing_and_is_refused() {
        let log = "quiet begins\nquiet ends\n";
        assert!(
            judge_between(log, SPEC)
                .unwrap_err()
                .contains("proves nothing")
        );
    }

    #[test]
    fn a_missing_begin_or_end_or_a_malformed_spec_is_refused() {
        assert!(judge_between("lease.revoked\nquiet ends\n", SPEC).is_err());
        assert!(judge_between("quiet begins\nlease.revoked\n", SPEC).is_err());
        assert!(judge_between("x", "a => b => c").is_err());
        assert!(judge_between("x", "a => b => => d").is_err());
    }
}
