//! `cargo xtask samples` — the book cannot rot.
//!
//! Walks three sample sources: the exercise corpus (directive-headed
//! `.lu` files under `principles/exercises/` — 260 files, the first
//! real cargo), the console transcripts on the pages beside them and on
//! `principles/EXERCISES.md`, which is the master for the chapter 1-6
//! exemplar batch (wolf-book#44), and every fenced wolf block in
//! `book/**/*.md`. Each
//! sample is executed against the pinned tools and its directive is
//! enforced. Diagnostics from `fail(…)` samples are snapshot-checked
//! under `snapshots/diagnostics/`. Samples named in
//! `samples-pending.toml` run report-only: their directives are
//! *expected* to fail today, and a sample that starts passing is a
//! flip — a hard error until the manifest row is removed, so a feature
//! landing is noticed, never silently absorbed.

use crate::console::ConsoleBlock;
use crate::directives::{parse_fence_info, parse_lu_header, Check};
use crate::fence::{segments, Segment};
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const SAMPLE_TIMEOUT: Duration = Duration::from_secs(20);

/// The budget for a GRADUATION probe — asking the other machine whether
/// it has started serving a program declared one-machine. That answer is
/// a watch, not a gate: the sample's verdict is already settled by the
/// machine that owns it. A program the other machine parks on (a
/// deadlock exercise under the native runtime, which has no detector)
/// must not cost the full sample budget on every run, forever.
const GRADUATION_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq)]
enum Origin {
    Corpus,
    Book { md: PathBuf },
}

#[derive(Debug, Clone)]
struct Sample {
    /// e.g. `ch03/ex3-2`, `ch22/tangle/main`, `book/front/notation/s1`
    id: String,
    dir: PathBuf,
    file_name: String,
    check: Check,
    origin: Origin,
    /// `warns(…)` on the fence or `//! warns:` in the header: the exact
    /// warning codes the compiler must print (wolf-book#21). Empty
    /// means "asserts nothing", not "warns nothing".
    warns: Vec<String>,
}

#[derive(Debug)]
struct Outcome {
    passed: bool,
    detail: String,
    /// The exit status this sample's own process carried, where the
    /// sample IS one process (`run`, `wolf-run`, `run(exit=trap(…))`).
    /// `None` where the verdict comes from `wolf conform-run` instead,
    /// which reports a verdict rather than an exit.
    exit: Option<i32>,
    /// That process's stderr, verbatim — what a declared refusal in
    /// `samples-os.toml` is compared against.
    stderr: String,
    /// That process's stdout, verbatim. A refusal that reaches the
    /// program as a ROW rather than as a driver message arrives
    /// here — `main` propagating one prints `error: <tag>` on stdout
    /// and exits 1 — so a `samples-os.toml` row can pin the words of a
    /// host refusal that never touches stderr (wolf-book#8, chapter 33's
    /// inherit set on windows).
    stdout: String,
    /// Rendered diagnostic text (fail samples), for snapshots and
    /// `diagnostic,from(…)` cross-checks.
    diagnostic: Option<String>,
    /// phase_reached reported by wolf, for corpus-export headers.
    phase_reached: Option<String>,
    /// Set when a one-machine fence's *other* machine now serves the
    /// program: the sample passes, and the fence has outlived its
    /// spelling. The runner reports it as a FLIP, which is how a
    /// per-machine note gets retired in the pin-bump commit instead of
    /// remembered (`principles/TWO-MACHINES.md`).
    graduates: Option<Graduation>,
}

#[derive(Debug)]
struct Graduation {
    detail: String,
    /// A wolf-run graduation observes lupin, rather than only a compiler verdict.
    observed: Option<MachineRun>,
}

/// A handled host refusal is not evidence that the demonstrated construct works.
/// The exception is compiler-only, host-named, and exact on BOTH machines.
fn declared_host_graduation(
    check: &Check,
    host: &str,
    outcome: &Outcome,
    row: &crate::oslane::Refusal,
) -> bool {
    if !matches!(check, Check::WolfRun { .. }) || row.os != host || !outcome.passed {
        return false;
    }
    let Some(observed) = outcome.graduates.as_ref().and_then(|g| g.observed.as_ref()) else {
        return false;
    };
    let Some(stdout) = row.stdout.as_deref() else {
        return false;
    };
    outcome.exit == Some(row.exit)
        && outcome.stdout == stdout
        && outcome.stderr == row.stderr
        && observed.code == Some(row.exit)
        && observed.stdout == stdout
        && observed.stderr == row.stderr
}

pub struct Tools {
    pub lupin: PathBuf,
    pub wolf: PathBuf,
}

pub fn locate_tools(root: &Path) -> Result<Tools> {
    let exe = |base: &str| {
        if cfg!(windows) {
            format!("{base}.exe")
        } else {
            base.to_string()
        }
    };
    let from_env = |var: &str| std::env::var_os(var).map(PathBuf::from);
    let sibling = |repo: &str, rel: &str, name: &str| {
        root.parent()
            .map(|p| p.join(repo).join(rel).join(exe(name)))
    };
    let lupin = from_env("LUPIN")
        .or_else(|| sibling("wolf-interp", "target/release", "lupin"))
        .filter(|p| p.is_file());
    // EXERCISES.md §5 pins "the wolf-lang debug build": conformance
    // diagnostics live on trunk's debug profile until the driver ships.
    let wolf = from_env("WOLF")
        .or_else(|| sibling("wolf-lang", "target/debug", "wolf"))
        .filter(|p| p.is_file());
    match (lupin, wolf) {
        (Some(lupin), Some(wolf)) => Ok(Tools { lupin, wolf }),
        (l, w) => bail!(
            "pinned tools not found (lupin: {}, wolf: {}) — build them at the \
             wolf-toolchain.toml revs or point LUPIN/WOLF at the binaries",
            l.map(|p| p.display().to_string())
                .unwrap_or_else(|| "missing".into()),
            w.map(|p| p.display().to_string())
                .unwrap_or_else(|| "missing".into()),
        ),
    }
}

#[derive(Debug, serde::Deserialize)]
struct PendingManifest {
    #[serde(default)]
    pending: Vec<PendingRow>,
}

#[derive(Debug, serde::Deserialize)]
struct PendingRow {
    id: String,
    blocker: String,
    owner: String,
}

pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let bless = args.iter().any(|a| a == "--bless");
    let self_test = args.iter().any(|a| a == "--self-test");
    let filter = args
        .iter()
        .position(|a| a == "--filter")
        .and_then(|i| args.get(i + 1))
        .cloned();

    let tools = locate_tools(root)?;
    println!("samples: lupin = {}", tools.lupin.display());
    println!("samples: wolf  = {}", tools.wolf.display());
    println!(
        "samples: SKIP extraction book/back/solutions.md — generated from the two places \
         solutions live, and this run reaches both directly: the exercise corpus under \
         principles/exercises/ (chapters 7+) and principles/EXERCISES.md §5, the master \
         for the chapter 1-6 exemplar batch (wolf-book#44). Every console block on both \
         is replayed below; cargo xtask backmatter --check holds the page to them"
    );

    if self_test {
        return selftest(root, &tools);
    }

    let pending: BTreeMap<String, PendingRow> = {
        let path = root.join("samples-pending.toml");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let manifest: PendingManifest = toml::from_str(&text)?;
        manifest
            .pending
            .into_iter()
            .map(|r| (r.id.clone(), r))
            .collect()
    };

    // The per-host ledger. Rows for other hosts are inert here; every
    // row's subject is still checked for existence on every lane.
    let os_ledger = crate::oslane::Ledger::load(root)?;
    let declined_ledger = crate::declined::Ledger::load(root)?;

    // ---- Collect ----
    let (corpus, member_count) = collect_corpus(root)?;
    let book = collect_book(root)?;
    let (repl_blocks, diag_checks) = (book.repl_blocks, book.diag_checks);
    let file_checks = book.file_checks;
    let mut console_blocks = book.console_blocks;
    let book_console = console_blocks.len();
    console_blocks.extend(collect_corpus_console(root)?);
    let corpus_console = console_blocks.len() - book_console;
    let programs = book.programs;
    let mut samples = corpus;
    samples.extend(book.samples);
    if let Some(f) = &filter {
        samples.retain(|s| s.id.contains(f.as_str()));
    }

    // ---- Execute ----
    let mut failures: Vec<String> = book.lint_failures;
    let mut flips: Vec<String> = Vec::new();
    let mut pass = 0usize;
    let mut pending_seen = 0usize;
    let mut refused_seen = 0usize;
    let mut warns_asserted = 0usize;
    let mut warned_undeclared: Vec<String> = Vec::new();
    let mut diagnostics: BTreeMap<String, String> = BTreeMap::new();
    let mut phases: BTreeMap<String, String> = BTreeMap::new();
    let started = Instant::now();

    for s in &samples {
        let outcome = execute(&tools, s).with_context(|| format!("running sample {}", s.id))?;
        if let Some(d) = &outcome.diagnostic {
            diagnostics.insert(s.id.clone(), d.clone());
        }
        if let Some(p) = &outcome.phase_reached {
            phases.insert(s.id.clone(), p.clone());
        }
        let is_pending = pending.contains_key(&s.id);
        // A declared per-host refusal answers first: on THIS host the
        // sample is expected to be refused, by name, in exactly these
        // words. Enforced both ways — wrong words fail, a pass flips.
        if let Some(row) = os_ledger.refusal(&s.id) {
            let host_graduation =
                declared_host_graduation(&s.check, crate::oslane::host_os(), &outcome, row);
            if is_pending {
                failures.push(format!(
                    "{}: named by both samples-pending.toml and samples-os.toml — \
                     a sample is pending everywhere or refused on one host, not both",
                    s.id
                ));
            } else if outcome.passed && !host_graduation {
                flips.push(format!(
                    "{}: samples-os.toml declares `{}` refused on {} at this pin, and it \
                     now PASSES — the host grew the feature; remove the row in the \
                     pin-bump commit (it was retiring at {})",
                    s.id, s.check, row.os, row.retires
                ));
            } else if host_graduation
                || (outcome.exit == Some(row.exit)
                    && outcome.stderr.trim_end() == row.stderr
                    && row
                        .stdout
                        .as_ref()
                        .is_none_or(|want| outcome.stdout.trim_end() == want))
            {
                refused_seen += 1;
                println!(
                    "samples: REFUSED({}) {} [{}] — declared: exit {}{}, retires at {} ({})",
                    row.os,
                    s.id,
                    s.check,
                    row.exit,
                    match row.stdout.as_deref() {
                        Some(w) => format!(", stdout {w:?}"),
                        None => String::new(),
                    },
                    row.retires,
                    row.note
                );
            } else {
                failures.push(format!(
                    "{}: the {} refusal drifted from samples-os.toml — the row is the \
                     book's claim about this host and it is now wrong\n     \
                     declared: exit {}, stdout {:?}\n       {}\n     actual: exit {:?}, \
                     stdout {:?}\n       {}",
                    s.id,
                    row.os,
                    row.exit,
                    row.stdout.as_deref().unwrap_or("<not declared>"),
                    row.stderr,
                    outcome.exit,
                    outcome.stdout.trim_end(),
                    if outcome.stderr.trim().is_empty() {
                        "<no stderr captured — this check reports a verdict, not one \
                         process's exit; a refusal row here needs execute() to \
                         say which machine's stderr it means>"
                            .to_string()
                    } else {
                        outcome.stderr.trim_end().to_string()
                    },
                ));
            }
            continue;
        }
        // A one-machine fence whose other machine now serves the
        // program: the sample passes and the SPELLING is stale. Same
        // handling as a pending row that starts passing, and for the
        // same reason — a feature landing is noticed, never absorbed.
        if let (Some(g), false) = (&outcome.graduates, is_pending) {
            let g = &g.detail;
            flips.push(format!(
                "{}: directive `{}` holds, but {g} — both machines serve this program \
                 now; graduate the fence to `run(…)`, retire the page's per-machine \
                 note, and close the ledger row in the pin-bump commit",
                s.id, s.check
            ));
        }
        match (outcome.passed, is_pending) {
            (true, false) => {
                // Snapshot check for every sample whose subject is a
                // tool's own text: static rejections, checked-build UB
                // findings, and audit-surface's manifest rule.
                let snapshotted = matches!(
                    s.check,
                    Check::Fail { .. } | Check::Ub { .. } | Check::Audit { .. }
                );
                if let (true, Some(diag)) = (snapshotted, &outcome.diagnostic) {
                    match check_snapshot(root, &s.id, diag, bless)? {
                        SnapshotResult::Ok => {}
                        SnapshotResult::Blessed => {
                            println!("samples: blessed snapshot for {}", s.id)
                        }
                        SnapshotResult::Mismatch(msg) => {
                            failures.push(format!("{}: {msg}", s.id));
                            continue;
                        }
                    }
                }
                // The warning ledger (wolf-book#21): a fence that
                // declares `warns(…)` is held to the exact set; one
                // that declares nothing and warns is counted and named
                // below, report-only, so the inventory is visible.
                if !s.warns.is_empty() {
                    if let Some(msg) = warning_verdict(&tools, s)? {
                        failures.push(format!("{}: {msg}", s.id));
                        continue;
                    }
                    warns_asserted += 1;
                } else {
                    let codes = undeclared_warnings(&tools, s);
                    if !codes.is_empty() {
                        warned_undeclared.push(format!("{} [{}]", s.id, codes.join(", ")));
                    }
                }
                pass += 1;
            }
            (false, false) => {
                failures.push(format!("{}: {}", s.id, outcome.detail));
            }
            (false, true) => {
                pending_seen += 1;
                let row = &pending[&s.id];
                println!(
                    "samples: PENDING {} [{}] — blocker: {} (owner: {})",
                    s.id, s.check, row.blocker, row.owner
                );
            }
            (true, true) => {
                flips.push(format!(
                    "{}: directive `{}` now PASSES but the sample is on \
                     samples-pending.toml (blocker was: {}) — the feature \
                     landed; remove the manifest row in the pin-bump commit",
                    s.id, s.check, pending[&s.id].blocker
                ));
            }
        }
    }

    // Pending rows that matched no sample are stale.
    for id in pending.keys() {
        if !samples.iter().any(|s| &s.id == id) && filter.is_none() {
            failures.push(format!(
                "samples-pending.toml names `{id}` but no such sample exists"
            ));
        }
    }
    // So are per-host rows — checked on every lane, not only the lane
    // the row applies to, so a typo cannot hide on two thirds of the
    // matrix.
    for id in os_ledger.all_refusal_ids() {
        if !samples.iter().any(|s| &s.id == id) && filter.is_none() {
            failures.push(format!(
                "samples-os.toml [[refusal]] names `{id}` but no such sample exists"
            ));
        }
    }

    // ---- diagnostic,from(…) cross-checks (doc truth) ----
    for (md, from_id, block_text) in &diag_checks {
        let captured = diagnostics.get(from_id).map(String::as_str);
        match diagnostic_verdict(pending.contains_key(from_id), captured, block_text) {
            DiagVerdict::Matches => {}
            DiagVerdict::Pending => println!(
                "samples: PENDING diagnostic,from({from_id}) on {} — the sample is on \
                 samples-pending.toml, so the shown text is compared the day its row \
                 leaves (blocker: {})",
                md.display(),
                pending[from_id].blocker
            ),
            DiagVerdict::NothingRan => failures.push(format!(
                "{}: diagnostic,from({from_id}) — no fail() sample with that id ran",
                md.display()
            )),
            DiagVerdict::Drifted => failures.push(format!(
                "{}: diagnostic,from({from_id}) drifted from the captured \
                 diagnostic — update the block from the real run",
                md.display()
            )),
        }
    }

    // ---- text,file(…) blocks: the page quotes a file in this repo ----
    for (md, line, path, block) in &file_checks {
        let full = root.join("samples").join(path);
        match std::fs::read_to_string(&full) {
            Err(e) => failures.push(format!(
                "{}:{line}: text,file({path}) — cannot read samples/{path}: {e}",
                md.display()
            )),
            Ok(text) => {
                if text != *block {
                    failures.push(format!(
                        "{}:{line}: text,file({path}) drifted from samples/{path} — \
                         the page and the fixture must be the same bytes",
                        md.display()
                    ));
                }
            }
        }
    }

    // ---- Console blocks (the prompt lines are output too) ----
    let console = if filter.is_none() {
        let pending_blockers: BTreeMap<String, String> = pending
            .iter()
            .map(|(id, row)| (id.clone(), row.blocker.clone()))
            .collect();
        crate::console::check(
            root,
            &tools,
            &console_blocks,
            &programs,
            &os_ledger,
            &pending_blockers,
        )?
    } else {
        crate::console::Report {
            checked: 0,
            corpus_checked: 0,
            corpus_skipped: Vec::new(),
            corpus_off_lane: Vec::new(),
            corpus_replayed: Vec::new(),
            skipped: Vec::new(),
            declared: Vec::new(),
            pending: Vec::new(),
            failures: Vec::new(),
        }
    };
    for line in &console.pending {
        println!("samples: PENDING {line}");
    }
    // A [[transcript]] row naming no block is stale, on every lane.
    if filter.is_none() {
        for key in os_ledger.all_transcript_blocks() {
            if !console_blocks
                .iter()
                .any(|b| &crate::console::block_key(root, b) == key)
            {
                failures.push(format!(
                    "samples-os.toml [[transcript]] names `{key}` but no console block \
                     opens there"
                ));
            }
        }
        // wolf-book#29, wolf-book#36: the declined ledger, both ways. A corpus
        // block nothing replays and no row explains is a hole; a row
        // whose block replays now is stale. The existence sweep is the
        // same discipline as the one above, and runs on EVERY lane so a
        // typo cannot hide on two thirds of the matrix — a row naming a
        // block that stood down for the host's own reason is silent
        // here by design, and that is what `corpus_off_lane` buys.
        for row in declined_ledger.rows() {
            if !console_blocks
                .iter()
                .any(|b| b.corpus_dir.is_some() && crate::console::block_key(root, b) == row.block)
            {
                failures.push(format!(
                    "samples-declined.toml names `{}` but no exercise-corpus console \
                     block opens there",
                    row.block
                ));
            }
        }
        failures.extend(crate::declined::audit(
            &declined_ledger,
            &console.corpus_skipped,
            &console.corpus_replayed,
        ));
    }
    failures.extend(console.failures.iter().cloned());

    // ---- Corpus export (the rot-proofing running both ways) ----
    let exported = export_corpus(root, &samples, &phases)?;

    // ---- Report ----
    let elapsed = started.elapsed();
    println!();
    println!(
        "samples: {} samples ({} corpus roots + {} corpus members on disk, {} book blocks)",
        samples.len(),
        samples
            .iter()
            .filter(|s| s.origin == Origin::Corpus)
            .count(),
        member_count,
        samples
            .iter()
            .filter(|s| matches!(s.origin, Origin::Book { .. }))
            .count(),
    );
    println!(
        "samples: {pass} passed, {pending_seen} pending (report-only), {} failed, {} flips in {:.1}s",
        failures.len(),
        flips.len(),
        elapsed.as_secs_f64()
    );
    println!(
        "samples: {} of {} console block(s) replayed against the pinned tools",
        console.checked,
        console_blocks.len(),
    );
    println!(
        "samples: of those, {} of {} book block(s) and {} of {} exercise-corpus block(s) \
         (wolf-book#24)",
        console.checked - console.corpus_checked,
        book_console,
        console.corpus_checked,
        corpus_console,
    );
    if os_ledger.here() > 0 {
        println!(
            "samples: samples-os.toml: {} row(s) apply to {} — {} declared \
             refusal(s) and {} declared transcript(s) held",
            os_ledger.here(),
            crate::oslane::host_os(),
            refused_seen,
            console.declared.len(),
        );
    }
    for d in &console.declared {
        println!("samples: DECLARED console {d}");
    }
    for s in &console.skipped {
        println!("samples: SKIP console {s}");
    }
    // wolf-book#24's second ask, standing where its first does not
    // reach: a corpus transcript this lane declines is named in the log,
    // never merely absent. Each line says what a replay of it would
    // need — an expression to type, a package on disk, an interactive
    // session — so the remainder is a known hole with a shape rather
    // than an invisible one.
    // wolf-book#24's second ask, kept, and wolf-book#29's answer to it
    // laid over the top: the runner still names every declined corpus
    // transcript on every run, and each line now carries the DECLARED
    // reason someone wrote beside the one the rule computed. "Not
    // replayed" is a row in samples-declined.toml, not a silence and
    // not a shrug.
    for (block, why) in &console.corpus_skipped {
        match declined_ledger.row(block) {
            Some(row) => println!(
                "samples: DECLINED corpus console {block} [{}]: {} — {}, retires at {}",
                row.class, row.needs, row.filed, row.retires
            ),
            None => println!("samples: SKIP corpus console {block}: {why}"),
        }
    }
    for (block, why) in &console.corpus_off_lane {
        println!(
            "samples: OFF-LANE corpus console {block}: {why} — replayed on the unix lane, \
             no declared row wanted"
        );
    }
    if filter.is_none() {
        let classes = declined_ledger
            .by_class()
            .iter()
            .map(|(c, n)| format!("{n} {c}"))
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "samples: samples-declined.toml: {} declared row(s) — {classes} (wolf-book#29)",
            declined_ledger.rows().len()
        );
        println!(
            "{}",
            raw_decline_line(
                crate::oslane::host_os(),
                console.corpus_skipped.len(),
                console.corpus_off_lane.len(),
            )
        );
    }
    if repl_blocks > 0 {
        println!(
            "samples: SKIP pending(wolf-interp REPL replay): {repl_blocks} wolf-repl block(s) counted, \
             not replayed — the REPL replay lane lands with the wolf-interp REPL replay"
        );
    }
    // wolf-book#21: the warning ledger. Asserted sets are gates; the
    // rest is the inventory the issue counts, named here on every run
    // so a dropped-row warning the interpreter cannot see is seen.
    println!(
        "samples: {warns_asserted} warning set(s) asserted by warns(…); {} sample(s) warn \
         with no warns(…) directive (report-only, wolf-book#21)",
        warned_undeclared.len()
    );
    for w in &warned_undeclared {
        println!("samples: WARNS undeclared {w}");
    }
    println!("samples: exported {exported} corpus programs to samples/export/corpus/book/");

    for f in &failures {
        eprintln!("samples: FAIL {f}");
    }
    for f in &flips {
        eprintln!("samples: FLIP {f}");
    }
    if !failures.is_empty() || !flips.is_empty() {
        bail!("{} failure(s), {} flip(s)", failures.len(), flips.len());
    }
    Ok(())
}

fn normalize(s: &str) -> String {
    s.lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_string()
}

// ---------------------------------------------------------------- corpus

fn collect_corpus(root: &Path) -> Result<(Vec<Sample>, usize)> {
    let base = root.join("principles/exercises");
    let mut lu_files = Vec::new();
    walk(&base, &mut |p| {
        if p.extension().and_then(|e| e.to_str()) == Some("lu") {
            lu_files.push(p.to_path_buf());
        }
    })?;
    lu_files.sort();
    let mut samples = Vec::new();
    let mut members = 0usize;
    for path in &lu_files {
        let source =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let header = parse_lu_header(&source)
            .with_context(|| format!("parsing directives in {}", path.display()))?;
        if header.member {
            members += 1;
            continue;
        }
        let check = header.check.with_context(|| {
            format!(
                "{}: corpus file has no `//! check:` directive",
                path.display()
            )
        })?;
        let rel = path.strip_prefix(&base).unwrap();
        let id = rel.with_extension("").to_string_lossy().replace('\\', "/");
        samples.push(Sample {
            id,
            dir: path.parent().unwrap().to_path_buf(),
            file_name: path.file_name().unwrap().to_string_lossy().into_owned(),
            check,
            origin: Origin::Corpus,
            warns: header.warns,
        });
    }
    Ok((samples, members))
}

/// The exercise corpus's console blocks (wolf-book#24), and the
/// doctrine page's (wolf-book#44).
///
/// `principles/exercises/*/EXERCISES.md` holds transcripts that nothing
/// replayed: the `.lu` solutions beside them have been executed since
/// the corpus existed, and the *output the pages paste* was compared
/// against nothing. Exercise 22-13 rode a stale toolchain stamp and two
/// wrong interface hashes through a green build at the v0.2.10 bump,
/// found by a grep rather than by a gate; wolf-book#28 then found exercise
/// 11-2's deadlock roster naming `task@219` where the interpreter says
/// `task@677`, wrong since the file grew a header comment at wolf-book#10 and
/// invisible for the same reason.
///
/// The block is bound to the exercise DIRECTORY rather than to a
/// program printed above it, because the corpus prints its solutions
/// from files: `$ lupin ex11-1.lu` means the checked-in `ch11/ex11-1.lu`.
/// Only `console` fences are parsed here — the `wolf` fences on these
/// pages are quotations of those same files, which `cargo xtask
/// backmatter --check` already holds to them.
///
/// `principles/EXERCISES.md` is collected too, by
/// `collect_exemplar_console` below: it is a SIBLING of
/// `principles/exercises/` rather than a child, so this walk alone
/// missed it for as long as it existed.
fn collect_corpus_console(root: &Path) -> Result<Vec<ConsoleBlock>> {
    let base = root.join("principles/exercises");
    let mut pages = Vec::new();
    walk(&base, &mut |p| {
        if p.file_name().and_then(|n| n.to_str()) == Some("EXERCISES.md") {
            pages.push(p.to_path_buf());
        }
    })?;
    pages.sort();
    let mut blocks = Vec::new();
    for md in &pages {
        let source =
            std::fs::read_to_string(md).with_context(|| format!("reading {}", md.display()))?;
        let dir = md.parent().unwrap().to_path_buf();
        let stem = format!(
            "exercises-{}",
            dir.file_name().unwrap_or_default().to_string_lossy()
        );
        harvest_console(md, &source, &stem, &mut |_| Some(dir.clone()), &mut blocks)?;
    }
    blocks.extend(collect_exemplar_console(root)?);
    Ok(blocks)
}

/// The doctrine page's own console blocks (wolf-book#44).
///
/// `principles/EXERCISES.md` is the MASTER for the exemplar batch —
/// chapters 1 through 6 — and the six corpus pages beside it say so in
/// their own first paragraph ("Exercises 3-1 through 3-5 are the
/// doctrine's exemplar batch and live in `principles/EXERCISES.md`
/// §5"). It is a sibling of `principles/exercises/`, not a child, so
/// the corpus walk above never reached it and the book walk never
/// reached it either: it sat outside both, with 25 console blocks that
/// nothing had ever replayed.
///
/// That it is the master is what made the hole cost something rather
/// than merely exist. `cargo xtask backmatter` harvests the chapter 1-6
/// solution bodies from THIS file (`backmatter::solutions` calls
/// `harvest` on it before it touches a single corpus page), so the
/// Solutions page the reader opens prints these fences and these
/// transcripts. The runner's own skip line for `book/back/solutions.md`
/// said the corpus "already executes it", which was true for chapters 7
/// and up and false for the first six.
///
/// A block here binds to a chapter DIRECTORY the way every other corpus
/// block does, and the page states the binding itself: "Programs live
/// in `principles/exercises/chNN/`. Commands are as run from each
/// chapter's directory." So the directory is read off the nearest
/// preceding `### Chapter N` heading. A console block that precedes the
/// first such heading belongs to the doctrine prose rather than to the
/// batch and is not collected — §4a quotes transcripts to argue about
/// them, which is a different act from pasting one as a result.
fn collect_exemplar_console(root: &Path) -> Result<Vec<ConsoleBlock>> {
    let md = root.join("principles/EXERCISES.md");
    if !md.is_file() {
        bail!(
            "{} is missing — the exemplar batch's master moved and the console \
             lane would go quiet without saying so",
            md.display()
        );
    }
    let source =
        std::fs::read_to_string(&md).with_context(|| format!("reading {}", md.display()))?;
    let chapters = exemplar_chapter_spans(&source);
    let mut blocks = Vec::new();
    let mut resolve = |line: usize| -> Option<PathBuf> {
        chapters
            .iter()
            .rev()
            .find(|(start, _)| *start < line)
            .map(|(_, ch)| root.join(format!("principles/exercises/ch{ch:02}")))
    };
    harvest_console(&md, &source, "exemplar", &mut resolve, &mut blocks)?;
    Ok(blocks)
}

/// `### Chapter N — …` headings, as (one-based line, N). The exemplar
/// batch's chapter boundaries; nothing else in the file uses `###` with
/// that shape.
fn exemplar_chapter_spans(source: &str) -> Vec<(usize, u32)> {
    let mut out = Vec::new();
    for (i, line) in source.lines().enumerate() {
        let Some(rest) = line.strip_prefix("### Chapter ") else {
            continue;
        };
        let num: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(n) = num.parse::<u32>() {
            out.push((i + 1, n));
        }
    }
    out
}

/// Pull the `console` fences out of one markdown page, asking `dir` for
/// the exercise directory each one binds to. `dir` returning `None`
/// means "this block is not part of the corpus" and the block is left
/// alone.
fn harvest_console(
    md: &Path,
    source: &str,
    stem: &str,
    dir: &mut impl FnMut(usize) -> Option<PathBuf>,
    blocks: &mut Vec<ConsoleBlock>,
) -> Result<()> {
    for seg in segments(source) {
        let Segment::Fence(f) = seg else { continue };
        let info = f.info.trim();
        if info != "console" && !info.starts_with("console,") {
            continue;
        }
        let line = f.open_line + 1;
        let Some(corpus_dir) = dir(line) else {
            continue;
        };
        let fi = parse_fence_info(info)
            .with_context(|| format!("{}: bad fence info `{info}`", md.display()))?;
        blocks.push(ConsoleBlock {
            stem: stem.to_string(),
            md: md.to_path_buf(),
            line,
            text: f.content.clone(),
            program: None,
            from: fi.from.clone(),
            fixture: fi.in_fixture.clone(),
            corpus_dir: Some(corpus_dir),
        });
    }
    Ok(())
}

// ------------------------------------------------------------------ book

type DiagCheck = (PathBuf, String, String);

/// What one pass over `book/**/*.md` yields: the executable samples, the
/// count of REPL transcripts (counted, replayed at the wolf-interp REPL replay), the
/// `diagnostic,from(…)` cross-checks, the console blocks (replayed
/// against the pinned tools), and the Part-1 lint's complaints.
struct BookScan {
    samples: Vec<Sample>,
    repl_blocks: usize,
    diag_checks: Vec<DiagCheck>,
    console_blocks: Vec<ConsoleBlock>,
    /// Sample id → the program as printed, for `console,from(id)`.
    programs: BTreeMap<String, String>,
    /// `text,file(path)` blocks: (markdown, line, path, block content).
    file_checks: Vec<(PathBuf, usize, String, String)>,
    lint_failures: Vec<String>,
}

/// The ownership vocabulary Part 1 does not teach (the chapters 3–6 pass's acceptance 4).
/// A reader finishes Part 1 writing real single-threaded wolf without
/// having met any of these; the extractor is what keeps that promise
/// honest, because prose can drift and a sample cannot.
const OWNERSHIP_TOKENS: [&str; 4] = ["mut", "take", "region", "shared"];

/// Which book files belong to Part 1, read from SUMMARY.md so the rule
/// follows the structure rather than a hardcoded chapter range.
fn part1_files(root: &Path) -> Result<std::collections::BTreeSet<PathBuf>> {
    Ok(crate::render::parse_summary(root)?
        .into_iter()
        .filter(|e| e.part.as_deref().is_some_and(|p| p.starts_with("Part 1")))
        .map(|e| e.path)
        .collect())
}

/// Ownership annotations in a block. Matched as whole tokens, so `taken`
/// and `mutation` stay ordinary identifiers, and never after a `.`:
/// an ownership annotation is a prefix keyword (`take p.lead`), while
/// `xs.take(3)` is the iterator combinator that happens to share the
/// word. The two are distinguishable only by position — a collision
/// worth knowing about, since it is also what a human grepping for a
/// codebase's move surface has to filter by hand.
///
/// One deliberate exception: the write-marked receiver,
/// `(mut xs).push(…)`. Since the wolf-lang/wolf-interp pin at a900b8c /
/// lupin 0.1.14, BOTH machines enforce X1's call-site mode on method
/// receivers — the compiler statically (E0804) and the interpreter with
/// `trap(exclusivity)` — so a Part-1 program that builds a `List` cannot
/// be written without it. Part 1 teaches it as "this call writes `xs`"
/// (§3.1) and defers the why to chapter 7; every other position of
/// `mut`, and all of `take`/`region`/`shared`, stay out of Part 1.
fn ownership_annotations(program: &str) -> Vec<&'static str> {
    let bytes = program.as_bytes();
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    // `(mut xs).push(…)` / `(mut cents).pop()`: `mut` opening a
    // parenthesized receiver that is immediately called through. The
    // declaration-mode `fn f(mut x: int)` also follows a `(`, but its
    // paren group is never followed by `.`, which is what tells the
    // two apart here just as it does in the grammar.
    let is_write_marked_receiver = |at: usize| {
        if bytes.get(at.wrapping_sub(1)) != Some(&b'(') {
            return false;
        }
        match program[at..].find(')') {
            Some(rel) => bytes.get(at + rel + 1) == Some(&b'.'),
            None => false,
        }
    };
    let mut hits: Vec<&'static str> = Vec::new();
    for tok in OWNERSHIP_TOKENS {
        let mut from = 0usize;
        while let Some(rel) = program[from..].find(tok) {
            let at = from + rel;
            from = at + tok.len();
            let before = at.checked_sub(1).map(|i| bytes[i]);
            let after = bytes.get(at + tok.len()).copied();
            if before.is_some_and(is_word) || after.is_some_and(is_word) {
                continue; // part of a longer identifier
            }
            if before == Some(b'.') {
                continue; // a method call, not an annotation
            }
            if tok == "mut" && is_write_marked_receiver(at) {
                continue; // the write-marked receiver Part 1 teaches
            }
            hits.push(tok);
            break;
        }
    }
    hits
}

fn collect_book(root: &Path) -> Result<BookScan> {
    let base = root.join("book");
    let part1 = part1_files(root)?;
    let mut lint_failures: Vec<String> = Vec::new();
    let mut md_files = Vec::new();
    walk(&base, &mut |p| {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // `_template.md` and friends are scaffolding, not book content:
        // their blocks are illustrative placeholders, never executed.
        // `solutions.md` is generated from the exercise corpus, and the
        // corpus is what this runner already executes — extracting it a
        // second time would run every solution twice under a second id.
        // The generator holds the page to its sources
        // (`cargo xtask backmatter --check`).
        if p.extension().and_then(|e| e.to_str()) == Some("md")
            && name != "SUMMARY.md"
            && name != "solutions.md"
            && !name.starts_with('_')
        {
            md_files.push(p.to_path_buf());
        }
    })?;
    md_files.sort();

    let extract_dir = root.join("samples/extracted");
    let _ = std::fs::remove_dir_all(&extract_dir);

    let mut samples = Vec::new();
    let mut repl_blocks = 0usize;
    let mut diag_checks = Vec::new();
    let mut console_blocks = Vec::new();
    let mut file_checks: Vec<(PathBuf, usize, String, String)> = Vec::new();
    let mut programs: BTreeMap<String, String> = BTreeMap::new();

    for md in &md_files {
        let source = std::fs::read_to_string(md)?;
        let rel = md.strip_prefix(&base).unwrap().with_extension("");
        let stem = rel.to_string_lossy().replace(['\\', '/'], "-");
        let out_dir = extract_dir.join(&stem);
        // Parts accumulate per markdown file.
        let mut parts: BTreeMap<String, String> = BTreeMap::new();
        let mut counter = 0usize;
        // The program a console block below is talking about: the last
        // wolf block on the page, which is how the chapters read.
        let mut last_program: Option<String> = None;
        for seg in segments(&source) {
            let Segment::Fence(f) = seg else { continue };
            if f.info.trim().is_empty() {
                continue;
            }
            let fi = parse_fence_info(&f.info)
                .with_context(|| format!("{}: bad fence info `{}`", md.display(), f.info))?;
            // A fence carrying `file(path)` quotes a file in this
            // repository — a member of a multi-file project, which is
            // not a standalone program and must not be compiled as one.
            // CI holds the page and the file to the same bytes.
            if let Some(path) = &fi.file {
                file_checks.push((md.clone(), f.open_line + 1, path.clone(), f.content.clone()));
                continue;
            }
            match fi.lang.as_str() {
                "wolf-repl" => {
                    repl_blocks += 1;
                    continue;
                }
                "diagnostic" => {
                    if let Some(from) = fi.from {
                        diag_checks.push((md.clone(), from, f.content.clone()));
                    }
                    continue;
                }
                "console" => {
                    console_blocks.push(ConsoleBlock {
                        stem: stem.clone(),
                        md: md.clone(),
                        line: f.open_line + 1,
                        text: f.content.clone(),
                        program: last_program.clone(),
                        from: fi.from.clone(),
                        fixture: fi.in_fixture.clone(),
                        corpus_dir: None,
                    });
                    continue;
                }
                "wolf" => {}
                _ => continue,
            }
            // Part-1 blocks carry no ownership annotations. Checked on the
            // block as written, so the failure names the block the author
            // has to fix rather than a stitched whole.
            if part1.contains(md) {
                for tok in ownership_annotations(&f.content) {
                    lint_failures.push(format!(
                        "{}:{}: Part-1 sample carries the ownership annotation `{tok}` — \
                         Part 1 teaches none of `mut`/`take`/`region`/`shared` (the chapters 3–6 pass's \
                         acceptance 4, narrowed at the a900b8c re-verify: the write-marked receiver \
                         `(mut xs).push(…)` is the one permitted form, because both \
                         machines enforce it at the pin); reshape the sample or move \
                         the material",
                        md.display(),
                        f.open_line + 1,
                    ));
                }
            }
            // wolf block: stitch parts, then decide whether it runs.
            let warns = fi.warns.clone();
            let (program, name) = match &fi.part {
                Some((name, cont)) => {
                    let acc = parts.entry(name.clone()).or_default();
                    if !cont && !acc.is_empty() {
                        bail!(
                            "{}:{}: part({name}) restarted without cont",
                            md.display(),
                            f.open_line + 1
                        );
                    }
                    acc.push_str(&f.content);
                    (parts[name].clone(), format!("part-{name}"))
                }
                None => {
                    counter += 1;
                    (f.content.clone(), format!("s{counter}"))
                }
            };
            let check = match fi.check {
                Some(c) => c,
                None => {
                    if fi.part.is_some() {
                        // Not the final slice yet: nothing to run.
                        continue;
                    }
                    Check::Compile
                }
            };
            last_program = Some(program.clone());
            // One directory per sample. Files in one directory are one
            // module, so two extracted blocks side by side collide
            // on `main` the moment either declares a `struct` — which is
            // every chapter from Part 2 on. The selftest has always
            // isolated its cases for this reason; book blocks need the
            // same isolation.
            let sample_dir = out_dir.join(&name);
            std::fs::create_dir_all(&sample_dir)?;
            let file_name = format!("{name}.lu");
            let mut headed = format!(
                "//! check: {}\n",
                check
                    .corpus_directive()
                    .unwrap_or_else(|| check.to_string())
            );
            headed.push_str("//! phase: run\n");
            headed.push_str(&format!(
                "// EXTRACTED by `cargo xtask samples` from {} — do not edit.\n",
                md.strip_prefix(root.parent().unwrap_or(root))
                    .unwrap_or(md)
                    .display()
            ));
            headed.push_str(&program);
            std::fs::write(sample_dir.join(&file_name), &headed)?;
            programs.insert(format!("book/{stem}/{name}"), program.clone());
            samples.push(Sample {
                id: format!("book/{stem}/{name}"),
                dir: sample_dir,
                file_name,
                check,
                origin: Origin::Book { md: md.clone() },
                warns,
            });
        }
    }
    Ok(BookScan {
        samples,
        repl_blocks,
        diag_checks,
        console_blocks,
        file_checks,
        programs,
        lint_failures,
    })
}

fn walk(dir: &Path, f: &mut impl FnMut(&Path)) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            walk(&path, f)?;
        } else {
            f(&path);
        }
    }
    Ok(())
}

// ------------------------------------------------------------- execution

/// Kill a timed-out sample and everything it started.
///
/// `wolf run` compiles the program and then EXECUTES it, so the process
/// this function spawns has a grandchild: the sample's own binary. Killing
/// the child alone leaves that binary running and holding the write end of
/// the pipes, and the reader threads below then block on `read_to_end`
/// forever — a hang, not a timeout, and the one this rig hit on the very
/// first two-machine run (`appx/exB-9`, a deadlock exercise: lupin traps
/// it, the native binary parks). So the child gets its own process group
/// and the whole group is signalled.
#[cfg(unix)]
fn kill_group(child: &mut std::process::Child) {
    let pid = child.id();
    let _ = Command::new("kill")
        .arg("-9")
        .arg("--")
        .arg(format!("-{pid}"))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let _ = child.kill();
}

#[cfg(not(unix))]
fn kill_group(child: &mut std::process::Child) {
    // No process groups here; the job-object equivalent is a bigger
    // change than this rig needs. A surviving grandchild on windows is
    // handled by not depending on the pipes closing — see the collector
    // below, which is what actually makes the timeout survivable.
    let _ = child.kill();
}

fn run_with_timeout(cmd: Command) -> Result<(Option<i32>, String, String)> {
    run_within(cmd, SAMPLE_TIMEOUT)
}

fn run_within(mut cmd: Command, budget: Duration) -> Result<(Option<i32>, String, String)> {
    use std::io::Read;
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    cmd.stdin(std::process::Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        cmd.process_group(0);
    }
    let mut child = cmd.spawn().with_context(|| format!("spawning {cmd:?}"))?;
    let mut stdout_pipe = child.stdout.take().unwrap();
    let mut stderr_pipe = child.stderr.take().unwrap();
    // The readers hand their buffers back over a channel and are never
    // joined. `read_to_end` returns when the WRITE END closes, and a
    // killed child's grandchild still holds it — so joining these
    // threads makes a hung program hang the runner instead of timing
    // out. That is what cancelled the ubuntu and windows samples lanes
    // at their 60-minute ceiling while macOS passed: five deadlock
    // exercises whose compiled binaries never return.
    let (tx_out, rx_out) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout_pipe.read_to_end(&mut buf);
        let _ = tx_out.send(buf);
    });
    let (tx_err, rx_err) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr_pipe.read_to_end(&mut buf);
        let _ = tx_err.send(buf);
    });
    let deadline = Instant::now() + budget;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Some(status);
        }
        if Instant::now() > deadline {
            kill_group(&mut child);
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    // Whatever arrived before the pipes went quiet. A process that left
    // a grandchild behind contributes what it had written; it does not
    // contribute a hang.
    const DRAIN: Duration = Duration::from_secs(2);
    let drain = |rx: std::sync::mpsc::Receiver<Vec<u8>>| {
        String::from_utf8_lossy(&rx.recv_timeout(DRAIN).unwrap_or_default()).into_owned()
    };
    let stdout = drain(rx_out);
    let stderr = drain(rx_err);
    match status {
        Some(s) => Ok((s.code(), stdout, stderr)),
        None => bail!("timed out after {budget:?}"),
    }
}

/// The two machines the book is true for. Every executable claim in
/// this repository names one of them or both; nothing runs unattributed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Machine {
    Lupin,
    Wolf,
}

impl Machine {
    fn label(self) -> &'static str {
        match self {
            Machine::Lupin => "lupin",
            Machine::Wolf => "wolf run",
        }
    }

    /// The status a trapping program carries out of this machine. The language
    /// rules the exit half of a trap per-machine and documents both:
    /// lupin exits 3, a compiled binary dies at 134. Appendix B prints
    /// the table. The trap KIND is the contract; this number is not.
    fn trap_exit(self) -> i32 {
        match self {
            Machine::Lupin => 3,
            Machine::Wolf => 134,
        }
    }
}

/// What one machine did with one program.
#[derive(Debug)]
struct MachineRun {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl MachineRun {
    /// Refusals and traps reach different streams on the two machines,
    /// and a refusal that arrives as a row reaches stdout. Both are
    /// searched, always, so a moved stream cannot pass for silence.
    fn says(&self, needle: &str) -> bool {
        self.stderr.contains(needle) || self.stdout.contains(needle)
    }
}

/// The sentence appended to every refusal the runner reports, because
/// the fix is never "wait" and a lane that reads only the first clause
/// will otherwise reach for `samples-pending.toml`.
const RUN_IS_BOTH: &str = " — a `run(…)` fence is a claim about both machines, and a machine that refuses has not met it. If one machine alone serves this program, spell the fence for that machine (`lupin-run(…)`, `wolf-run(…)`), give the prose the per-machine note, and file the chapter ledger row with an owner (principles/TWO-MACHINES.md)";

fn machine_run(m: Machine, tools: &Tools, s: &Sample) -> Result<MachineRun> {
    machine_run_within(m, tools, s, SAMPLE_TIMEOUT)
}

/// A machine the sample's verdict depends on. A program that never
/// returns has not met its claim, so the timeout is reported as the
/// failure it is rather than aborting the run: before wolf-book#10 only a
/// declared `wolf-run(…)` sample could hang the compiler lane, and now
/// every `run(…)` sample reaches it.
fn machine_gate(m: Machine, tools: &Tools, s: &Sample) -> MachineRun {
    machine_run(m, tools, s).unwrap_or_else(|e| MachineRun {
        code: None,
        stdout: String::new(),
        stderr: format!("<{m:?} never returned: {e}>"),
    })
}

/// The other machine, asked on a short budget and allowed to say
/// nothing. A probe that times out has not met the claim, which is the
/// only thing the caller wants to know.
fn machine_probe(m: Machine, tools: &Tools, s: &Sample) -> Option<MachineRun> {
    machine_run_within(m, tools, s, GRADUATION_TIMEOUT).ok()
}

/// Has the COMPILER started serving a program declared interpreter-only?
///
/// This asks `wolf conform-run`, which reaches a verdict without code
/// generation and without ever executing the program. Two reasons, and
/// both were learned from CI rather than guessed. It is ~3ms against a
/// compile and a link, and a one-machine sample must not cost a native
/// build on every run of every lane forever. And it cannot hang: some of
/// these programs are deadlock exercises whose compiled binaries never
/// return by design, so a probe that RUNS them is a probe that parks.
///
/// **The workaround this used to carry is retired.** From wolf-book#10
/// to the 0.2.15 pin the probe could not read the verdict, because the
/// default lane stamped `unsupported` on a program it had lowered
/// cleanly as well as on one it declined — the very row chapter 7's
/// ledger carried as wolf-lang#150 since the ledger sweep ("the compiler has
/// exactly one reader-showable voice"). So it reconstructed the answer
/// from two proxies: a `fail(` prefix, or the presence of
/// `x-unsupported-construct`.
///
/// wolf-lang#427's `[proto.record.pass]` ends that. A clean lowering on the
/// default lane is `pass`, measured on both release archives with one
/// `print` program: `"verdict":"pass"` at `"phase_reached":"wir"` on
/// 0.2.16, `"verdict":"unsupported"` at the same phase on 0.2.15. The
/// probe reads the verdict now, which is both simpler and STRICTLY
/// STRONGER — the old proxies could not see a decline that carried
/// neither marker, and this cannot miss one, because anything that is
/// not `pass` is the compiler declining to serve the program.
///
/// Reporting a graduation as a FLIP is the point — the runner
/// remembers so nobody has to.
fn compiler_still_declines(tools: &Tools, s: &Sample) -> bool {
    match conform_run_with(tools, s, false) {
        // No verdict at all is not evidence that anything changed.
        Err(_) => true,
        // `pass` is the compiler saying it lowered the program cleanly
        // ([proto.record.pass]). Every other verdict — `fail(CODE)`,
        // `unsupported`, anything the record grows later — is the
        // compiler not serving it.
        Ok(r) => r.verdict != "pass",
    }
}

fn machine_run_within(
    m: Machine,
    tools: &Tools,
    s: &Sample,
    budget: Duration,
) -> Result<MachineRun> {
    let mut cmd = match m {
        Machine::Lupin => {
            let mut c = Command::new(&tools.lupin);
            c.arg(&s.file_name);
            c
        }
        Machine::Wolf => {
            let mut c = Command::new(&tools.wolf);
            c.arg("run").arg(&s.file_name);
            c
        }
    };
    cmd.current_dir(&s.dir);
    let (code, stdout, stderr) = run_within(cmd, budget)?;
    Ok(MachineRun {
        code,
        stdout,
        stderr,
    })
}

/// A machine's refusal to serve the program AT ALL, in its own words.
/// This is the absence of product, not a diagnostic about the reader's
/// program (TONE's tense discipline draws that line), and it is the
/// thing this rig used never to look at on the compiler's side.
fn refusal(r: &MachineRun) -> Option<String> {
    let line = |needle: &str| {
        r.stderr
            .lines()
            .chain(r.stdout.lines())
            .find(|l| l.contains(needle))
            .map(|l| l.trim().to_string())
    };
    // The refusal is quoted in the machine's own words, because WHICH
    // construct was refused is the whole content of the finding: it is
    // what routes a ledger row to the campaign that owns it. Reporting
    // only "the compiler refused" would repeat, in the rig, the mistake
    // this rule exists to fix.
    line("cannot compile this yet").or_else(|| line("unsupported:"))
}

/// `[conf.exit]`, and the prose grep it retires.
///
/// From wolf-book#51 to the 0.2.15 pin this rig answered "did the program
/// actually RUN?" by grepping the driver's own closing line, *the
/// package does not compile*. It had to: `wolf run` exited **1** when
/// the package did not compile, which is the same 1 a program that ran
/// and returned an error exits with, so `meets` comparing the number
/// alone credited a program the compiler never built — four pin bumps
/// of it, and two real samples living on it (`book/ch15/s5`,
/// `ch15/ex15-2`, green at wolf 0.2.12 while `wolf run` answered
/// `E0402: link takes 1 argument, but this call passes 0`).
///
/// wolf-lang#427 ruled it away and named this harness while doing it.
/// `[conf.exit.static]` puts a rejection at **2**, `[conf.exit.refused]`
/// a refusal at **4**, and `[conf.exit.collide]` gives the guarantee in
/// the one direction a harness needs — "a rejection or a refusal NEVER
/// exits 0 or 1 … a harness distinguishing outcomes by grepping a
/// driver's prose is a harness owed this clause."
///
/// Measured on both release archives at the wolf-book#61 bump, one rejected
/// program, one command: `wolf run` exits **2** at 0.2.16 and exited
/// **1** at 0.2.15.
///
/// So the STATUS settles every fence whose claim is 0 or 1, on its own,
/// with no text read at all. Only a claim that OVERLAPS the two
/// reserved numbers has to ask anything further, and what it asks is
/// the record, where the outcome is data rather than a number
/// ([proto.invoke.exit], [proto.record.verdict]) — which is where the
/// clause sends it.
const EXIT_REJECTED: i32 = 2;
const EXIT_REFUSED: i32 = 4;

/// Can this status ALONE say the program ran? `None` means it cannot,
/// and the caller has to read the record.
fn ran_by_status(code: Option<i32>) -> Option<bool> {
    match code {
        Some(c) if c == EXIT_REJECTED || c == EXIT_REFUSED => None,
        // Every other number is the program's own answer, passed
        // through by `[conf.exit.class]`'s first row.
        Some(_) => Some(true),
        // Killed or timed out. Nothing to credit either way, and the
        // caller reports the missing status as its own failure.
        None => Some(true),
    }
}

/// The sentence a reserved status earns when the record says the
/// program never ran. Split out so the two callers word it once.
fn never_ran_detail(code: i32, verdict: &str, construct: Option<&str>) -> String {
    let what = if code == EXIT_REJECTED {
        "a rejection"
    } else {
        "a refusal"
    };
    format!(
        "exited {code}, which `[conf.exit]` reserves for {what}, and `wolf conform-run` \
         answers `{verdict}`{} — so nothing ran, and the status is the compiler's rather \
         than the program's",
        construct.map(|c| format!(" ({c})")).unwrap_or_default()
    )
}

/// Did this machine meet the fence's exit-and-stdout claim?
///
/// No text is read to decide it. `[conf.exit.collide]` guarantees that
/// a rejection and a refusal are never 0 or 1, so a fence claiming
/// either number is settled by the status; and a fence claiming one of
/// the two RESERVED numbers is refused outright, because the status
/// alone cannot say whether the program ran and no block in this book
/// makes that claim. If one ever does, it reads the record — the
/// clause says which, and this is the place to put it.
fn meets(r: &MachineRun, exit: i32, stdout: Option<&str>) -> std::result::Result<(), String> {
    if r.code != Some(exit) {
        let mut why = format!("exited {:?}, expected {exit}", r.code);
        if ran_by_status(r.code).is_none() {
            why.push_str(&format!(
                " — and {:?} is one of `[conf.exit]`'s two reserved statuses ({EXIT_REJECTED} a \
                 rejection, {EXIT_REFUSED} a refusal), so the program never ran and the status \
                 is the tool's rather than the program's",
                r.code.unwrap_or_default()
            ));
        }
        if !r.stderr.trim().is_empty() {
            why.push_str(&format!(" (stderr: {})", r.stderr.trim()));
        }
        return Err(why);
    }
    if ran_by_status(Some(exit)).is_none() {
        return Err(format!(
            "a fence may not claim `exit={exit}`: `[conf.exit]` reserves {EXIT_REJECTED} for a \
             rejection and {EXIT_REFUSED} for a refusal, and a status alone cannot tell either \
             from a program that returned the same number ([conf.exit.collide]). Spell the \
             rejection `fail(CODE)`, which asks the record"
        ));
    }
    if let Some(want) = stdout {
        let got = r.stdout.trim_end_matches('\n');
        if got != want {
            return Err(format!("stdout mismatch: expected {want:?}, got {got:?}"));
        }
    }
    Ok(())
}

/// Did this machine die nonzero, having actually built the program?
///
/// This is the directive `[conf.exit]` does NOT settle on its own, and
/// the reason the clause has a `.collide` paragraph: a rejection (2)
/// and a refusal (4) are nonzero too, so "nonzero" would pass anything
/// without a guard. The status narrows it to two numbers and the
/// RECORD decides those two, which is what `[conf.exit.collide]` tells
/// a harness to do — the verdict is data there, not a number.
///
/// Asymmetric between the machines, deliberately. The compiler has a
/// record this rig can read, so a wolf answer of 2 or 4 is settled
/// exactly. The interpreter's record would need `lupin conform-run`
/// and a second protocol reader, so a lupin answer of 2 or 4 is
/// refused without appeal: those two numbers have meant "did not run"
/// on that machine since before the clause existed, and the residual
/// `[conf.exit.collide]` case — a program that returns 2 or 4 itself —
/// would be a FALSE FAILURE, which is loud, rather than a false pass,
/// which is the defect this guard exists to stop.
fn meets_nonzero(
    m: Machine,
    tools: &Tools,
    s: &Sample,
    r: &MachineRun,
    stdout: Option<&str>,
) -> std::result::Result<(), String> {
    match r.code {
        Some(0) => Err("exited 0, expected a nonzero status".to_string()),
        None => Err("no exit status (killed or timed out), expected a nonzero one".to_string()),
        Some(code) => {
            if ran_by_status(Some(code)).is_none() {
                match m {
                    Machine::Wolf => match conform_run_with(tools, s, false) {
                        Ok(cr) if cr.verdict == "pass" => {}
                        Ok(cr) => {
                            return Err(never_ran_detail(
                                code,
                                &cr.verdict,
                                cr.unsupported_construct.as_deref(),
                            ))
                        }
                        Err(e) => {
                            return Err(format!(
                                "exited {code}, one of `[conf.exit]`'s two reserved statuses, \
                                 and the record that would settle it is unreadable: {e}"
                            ))
                        }
                    },
                    Machine::Lupin => {
                        return Err(format!(
                            "exited {code}, which `[conf.exit]` reserves for a rejection \
                             ({EXIT_REJECTED}) or a refusal ({EXIT_REFUSED}); this rig reads no \
                             record from the interpreter, so a reserved status is not credited \
                             to a program (stderr: {})",
                            r.stderr.trim()
                        ))
                    }
                }
            }
            if let Some(want) = stdout {
                let got = r.stdout.trim_end_matches('\n');
                if got != want {
                    return Err(format!("stdout mismatch: expected {want:?}, got {got:?}"));
                }
            }
            Ok(())
        }
    }
}

/// Did this machine fault, naming that kind? lupin spells a defined
/// fault `trap(kind)` and the UB checker's faults `file: ub(clause)`;
/// the compiled binary spells it `wolf-trap: kind`.
fn traps(m: Machine, r: &MachineRun, kind: &str) -> std::result::Result<(), String> {
    let named = match m {
        Machine::Lupin => r.says(&format!("trap({kind})")) || r.says(&format!(": {kind}(")),
        Machine::Wolf => r.says(&format!("wolf-trap: {kind}")) || r.says(&format!("trap({kind})")),
    };
    if !named {
        return Err(format!(
            "expected the {kind} trap named; exit {:?}, stderr: {}",
            r.code,
            r.stderr.trim()
        ));
    }
    let want = m.trap_exit();
    if r.code != Some(want) {
        return Err(format!(
            "trap named but exit {:?}, expected {want} ({} traps at {want}; D60 rules the \
             status per-machine)",
            r.code,
            m.label()
        ));
    }
    Ok(())
}

fn execute(tools: &Tools, s: &Sample) -> Result<Outcome> {
    match &s.check {
        // A `run(…)` fence is a claim about BOTH machines, and a
        // machine that refuses has not met it (TWO-MACHINES.md). Before
        // wolf-book#10 this arm asked lupin alone, so a program the compiler
        // declined by conservatism was scored green and printed at a
        // reader as if `wolf run` served it.
        Check::Run { exit, stdout } => {
            let lupin = machine_gate(Machine::Lupin, tools, s);
            let wolf = machine_gate(Machine::Wolf, tools, s);
            let mut why: Vec<String> = Vec::new();
            if let Err(e) = meets(&lupin, *exit, stdout.as_deref()) {
                why.push(format!("lupin: {e}"));
            }
            match refusal(&wolf) {
                Some(word) => why.push(format!("wolf run: {word}{}", RUN_IS_BOTH)),
                None => {
                    if let Err(e) = meets(&wolf, *exit, stdout.as_deref()) {
                        why.push(format!("wolf run: {e}"));
                    }
                }
            }
            let blamed = if meets(&lupin, *exit, stdout.as_deref()).is_err() {
                &lupin
            } else {
                &wolf
            };
            Ok(Outcome {
                passed: why.is_empty(),
                detail: why.join("\n     "),
                // Two processes ran; the fields a `samples-os.toml`
                // refusal row compares are the failing machine's, and
                // lupin's when both agree.
                exit: blamed.code,
                stderr: blamed.stderr.clone(),
                stdout: blamed.stdout.clone(),
                diagnostic: None,
                phase_reached: None,
                graduates: None,
            })
        }
        // Both machines, outcome class only. The number is not the
        // claim because the specification says it is not: see the
        // directive's own doc comment and `[conf.trap.exit]`.
        Check::RunNonzero { stdout } => {
            let lupin = machine_gate(Machine::Lupin, tools, s);
            let wolf = machine_gate(Machine::Wolf, tools, s);
            let mut why: Vec<String> = Vec::new();
            if let Err(e) = meets_nonzero(Machine::Lupin, tools, s, &lupin, stdout.as_deref()) {
                why.push(format!("lupin: {e}"));
            }
            match refusal(&wolf) {
                Some(word) => why.push(format!("wolf run: {word}{}", RUN_IS_BOTH)),
                None => {
                    if let Err(e) = meets_nonzero(Machine::Wolf, tools, s, &wolf, stdout.as_deref())
                    {
                        why.push(format!("wolf run: {e}"));
                    }
                }
            }
            let blamed =
                if meets_nonzero(Machine::Lupin, tools, s, &lupin, stdout.as_deref()).is_err() {
                    &lupin
                } else {
                    &wolf
                };
            Ok(Outcome {
                passed: why.is_empty(),
                detail: why.join("\n     "),
                exit: blamed.code,
                stderr: blamed.stderr.clone(),
                stdout: blamed.stdout.clone(),
                diagnostic: None,
                phase_reached: None,
                graduates: None,
            })
        }
        // The interpreter alone, by declaration. The compiler is still
        // asked — not to score the sample, but to notice the day it
        // starts serving the program, so the fence and the page's
        // per-machine note retire in the pin-bump commit.
        Check::LupinRun { exit, stdout } => {
            let lupin = machine_gate(Machine::Lupin, tools, s);
            let passed = meets(&lupin, *exit, stdout.as_deref());
            let graduates = (!compiler_still_declines(tools, s)).then(|| Graduation {
                detail: "the compiler no longer declines this program".to_string(),
                observed: None,
            });
            Ok(Outcome {
                passed: passed.is_ok(),
                detail: match passed {
                    Ok(()) => String::new(),
                    Err(e) => format!("lupin: {e}"),
                },
                exit: lupin.code,
                stderr: lupin.stderr.clone(),
                stdout: lupin.stdout.clone(),
                diagnostic: None,
                phase_reached: None,
                graduates,
            })
        }
        // `run(exit=trap(k))` is a `run(…)` fence and carries the same
        // claim: both machines fault, and both name the kind. The exit
        // status is the one half that is per-machine — the language rules it so,
        // and Appendix B prints the table — hence `trap_exit()` rather
        // than one number.
        Check::Trap { kind } => {
            let lupin = machine_gate(Machine::Lupin, tools, s);
            let wolf = machine_gate(Machine::Wolf, tools, s);
            let mut why: Vec<String> = Vec::new();
            if let Err(e) = traps(Machine::Lupin, &lupin, kind) {
                why.push(format!("lupin: {e}"));
            }
            match refusal(&wolf) {
                Some(word) => why.push(format!("wolf run: {word}{}", RUN_IS_BOTH)),
                None => {
                    if let Err(e) = traps(Machine::Wolf, &wolf, kind) {
                        why.push(format!("wolf run: {e}"));
                    }
                }
            }
            Ok(Outcome {
                passed: why.is_empty(),
                detail: why.join("\n     "),
                exit: lupin.code,
                stderr: lupin.stderr.clone(),
                stdout: lupin.stdout.clone(),
                // The snapshotted trap text is the interpreter's: it is
                // the one the chapters print.
                diagnostic: Some(lupin.stderr.trim_end().to_string()),
                phase_reached: None,
                graduates: None,
            })
        }
        // NO GRADUATION PROBE, deliberately. A trap claim retires on a
        // RUNTIME fact — the compiled binary faulting the same way — and
        // the cheap probe cannot see that: it never executes anything,
        // and the compiler accepts every one of these programs happily.
        // (Measured: `appx/exB-4` compiles and exits 0 without trapping;
        // the two deadlock exercises compile and then park forever, which
        // is what a probe that ran them would do too.) Guessing from a
        // compile-time verdict would report a graduation that has not
        // happened, so these rows retire by hand, against the ledger row
        // and the spec clause that put them here.
        Check::LupinTrap { kind } => {
            let lupin = machine_gate(Machine::Lupin, tools, s);
            let passed = traps(Machine::Lupin, &lupin, kind);
            let graduates: Option<Graduation> = None;
            Ok(Outcome {
                passed: passed.is_ok(),
                detail: match passed {
                    Ok(()) => String::new(),
                    Err(e) => format!("lupin: {e}"),
                },
                exit: lupin.code,
                stderr: lupin.stderr.clone(),
                stdout: lupin.stdout.clone(),
                diagnostic: Some(lupin.stderr.trim_end().to_string()),
                phase_reached: None,
                graduates,
            })
        }
        Check::Fail { code } => {
            let (verdict, diag, phase) = conform_run(tools, s)?;
            let want = format!("fail({code})");
            Ok(Outcome {
                passed: verdict == want,
                detail: format!("wolf verdict `{verdict}`, expected `{want}`"),
                // A conformance verdict is not one process's exit.
                exit: None,
                stderr: String::new(),
                stdout: String::new(),
                diagnostic: Some(diag),
                phase_reached: phase,
                graduates: None,
            })
        }
        Check::Ub { row } => {
            // Undefined behavior is the one verdict the book will not
            // take on a single machine's word: lupin's oracle has to
            // fault the program and the compiler's checked build has to
            // name the same row. The snapshot keeps the E1401.
            let mut cmd = Command::new(&tools.lupin);
            cmd.arg(&s.file_name).current_dir(&s.dir);
            let (code, _out, err) = run_with_timeout(cmd)?;
            let oracle = err.contains(": ub(") && code == Some(3);
            let checked = conform_run_with(tools, s, true)?;
            let named =
                checked.verdict == "ub(mem.ub)" && checked.ub_row.as_deref() == Some(row.as_str());
            let detail = if oracle {
                format!(
                    "wolf --checked said verdict `{}` row `{}`, expected `ub(mem.ub)` row `{row}`",
                    checked.verdict,
                    checked.ub_row.as_deref().unwrap_or("<none>"),
                )
            } else {
                format!("lupin did not fault: exit {code:?}, stderr: {}", err.trim())
            };
            Ok(Outcome {
                passed: oracle && named,
                detail,
                exit: None,
                stderr: String::new(),
                stdout: String::new(),
                diagnostic: Some(checked.diagnostic),
                phase_reached: checked.phase,
                graduates: None,
            })
        }
        Check::Audit { code } => {
            let mut cmd = Command::new(&tools.wolf);
            cmd.arg("audit-surface")
                .arg(format!("./{}", s.file_name))
                .current_dir(&s.dir);
            let (_code, _out, err) = run_with_timeout(cmd)?;
            // The ring inventory goes to stdout; stderr carries the
            // rendered diagnostics and one summary line. The snapshot is
            // the diagnostics.
            let diag: String = err
                .lines()
                .filter(|l| !l.starts_with("wolf audit-surface:"))
                .collect::<Vec<_>>()
                .join("\n");
            Ok(Outcome {
                passed: err.contains(&format!("error[{code}]")),
                detail: format!(
                    "`wolf audit-surface` did not report {code}; stderr: {}",
                    err.trim()
                ),
                exit: None,
                stderr: String::new(),
                stdout: String::new(),
                diagnostic: Some(normalize(&diag)),
                phase_reached: None,
                graduates: None,
            })
        }
        // The compiler builds and runs it: `wolf run` compiles the
        // module and executes the binary in one step, which is the
        // reader-facing spelling and the honest one.
        Check::WolfRun { exit, stdout } => {
            let wolf = machine_gate(Machine::Wolf, tools, s);
            let passed = meets(&wolf, *exit, stdout.as_deref());
            // The other half of the one-machine rule, read the other
            // way: the interpreter is asked too, so the day it serves a
            // program declared compiler-only is the day the runner says
            // so rather than the day someone re-probes by hand.
            let graduates = machine_probe(Machine::Lupin, tools, s)
                .filter(|l| refusal(l).is_none() && meets(l, *exit, stdout.as_deref()).is_ok())
                .map(|observed| Graduation {
                    detail: format!("`lupin` now meets `run(exit={exit}…)` too"),
                    observed: Some(observed),
                });
            Ok(Outcome {
                passed: passed.is_ok(),
                detail: match passed {
                    Ok(()) => String::new(),
                    Err(e) => format!("wolf run: {e}"),
                },
                exit: wolf.code,
                stderr: wolf.stderr.clone(),
                stdout: wolf.stdout.clone(),
                diagnostic: None,
                phase_reached: None,
                graduates,
            })
        }
        Check::Compile => {
            let (verdict, diag, phase) = conform_run(tools, s)?;
            let passed = !verdict.starts_with("fail(");
            Ok(Outcome {
                passed,
                detail: format!("wolf verdict `{verdict}` — the block must compile clean"),
                exit: None,
                stderr: String::new(),
                stdout: String::new(),
                diagnostic: Some(diag),
                phase_reached: phase,
                graduates: None,
            })
        }
    }
}

/// What one `wolf conform-run` invocation reported.
struct ConformRun {
    verdict: String,
    diagnostic: String,
    phase: Option<String>,
    /// `x-ub-row` — present only on a `ub(…)` verdict from `--checked`.
    ub_row: Option<String>,
    /// `x-unsupported-construct` — the construct the compiler declines,
    /// in its own words. Present exactly when the conservatism ledger
    /// answered, which makes it the signal a graduation probe wants:
    /// the refusal itself goes to stderr, and the verdict is a bare
    /// `unsupported` that a clean program also reports.
    unsupported_construct: Option<String>,
    /// `warnings[].code` — every warning the compiler printed, sorted
    /// and deduplicated. The protocol record carries them whatever the
    /// verdict, which is what lets a fence assert them without a build.
    warnings: Vec<String>,
}

/// Run `wolf conform-run ./file` and split its output into the verdict
/// JSON (last line, stdout) and the rendered human diagnostic.
fn conform_run(tools: &Tools, s: &Sample) -> Result<(String, String, Option<String>)> {
    let r = conform_run_with(tools, s, false)?;
    Ok((r.verdict, r.diagnostic, r.phase))
}

fn conform_run_with(tools: &Tools, s: &Sample, checked: bool) -> Result<ConformRun> {
    let mut cmd = Command::new(&tools.wolf);
    // The ./ prefix matters: bare relative paths lose their parent
    // directory in package-root resolution (EXERCISES.md audit ledger,
    // finding 2 — ba:papercut, wolf-lang driver).
    cmd.arg("conform-run");
    if checked {
        cmd.arg("--checked");
    }
    cmd.arg(format!("./{}", s.file_name)).current_dir(&s.dir);
    let (_code, out, err) = run_with_timeout(cmd)?;
    let json_line = out
        .lines()
        .rev()
        .find(|l| l.trim_start().starts_with('{'))
        .unwrap_or("");
    let parsed: serde_json::Value = serde_json::from_str(json_line).with_context(|| {
        format!(
            "no verdict JSON from wolf for {} (stdout: {out:?}, stderr: {err:?})",
            s.id
        )
    })?;
    let verdict = parsed
        .get("verdict")
        .and_then(|v| v.as_str())
        .unwrap_or("<none>")
        .to_string();
    let phase = parsed
        .get("phase_reached")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let ub_row = parsed
        .get("x-ub-row")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let unsupported_construct = parsed
        .get("x-unsupported-construct")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let mut warnings: Vec<String> = parsed
        .get("warnings")
        .and_then(|v| v.as_array())
        .map(|ws| {
            ws.iter()
                .filter_map(|w| w.get("code").and_then(|c| c.as_str()))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    warnings.sort();
    warnings.dedup();
    // The human-rendered diagnostic: everything before the JSON line,
    // wherever the driver put it.
    let mut diag = String::new();
    for l in out.lines() {
        if std::ptr::eq(l, json_line) || l == json_line {
            continue;
        }
        diag.push_str(l);
        diag.push('\n');
    }
    if diag.trim().is_empty() {
        diag = err;
    }
    Ok(ConformRun {
        verdict,
        diagnostic: normalize(&diag),
        phase,
        ub_row,
        unsupported_construct,
        warnings,
    })
}

/// The warning ledger (wolf-book#21). What the compiler prints as
/// warnings is asked of `wolf conform-run`, which reports them in its
/// record at every verdict, so no build and no execution is spent on
/// it. Three answers:
///
///   `Ok(None)`      — the sample's warnings are what it declares
///                     (nothing declared, nothing printed included);
///   `Ok(Some(msg))` — a difference the sample must answer for, in
///                     either direction: it declares `warns(…)` and
///                     the compiler printed another set;
///   `Err(_)`        — the compiler gave no record at all.
///
/// A sample that declares nothing and warns anyway is NOT a failure
/// here — that is the 87-site inventory wolf-book#21 catalogues, and
/// converting it to red in one lane would hide the finding behind a
/// wall. The caller counts those and names them in the log instead.
fn warning_verdict(tools: &Tools, s: &Sample) -> Result<Option<String>> {
    let r = conform_run_with(tools, s, false)?;
    if s.warns.is_empty() {
        return Ok(None);
    }
    if r.warnings == s.warns {
        return Ok(None);
    }
    Ok(Some(format!(
        "warns({}) declared, but the compiler printed [{}] — the fence asserts the exact \
         set, in both directions",
        s.warns.join(", "),
        r.warnings.join(", "),
    )))
}

/// The report-only half of the ledger: the warnings a sample prints
/// while declaring none. Empty when the sample declares any.
fn undeclared_warnings(tools: &Tools, s: &Sample) -> Vec<String> {
    if !s.warns.is_empty() {
        return Vec::new();
    }
    conform_run_with(tools, s, false)
        .map(|r| r.warnings)
        .unwrap_or_default()
}

// ------------------------------------------------------------- snapshots

enum SnapshotResult {
    Ok,
    Blessed,
    Mismatch(String),
}

/// What a `diagnostic,from(id)` block is worth on this run.
#[derive(Debug, PartialEq, Eq)]
enum DiagVerdict {
    /// The page shows the text the compiler printed.
    Matches,
    /// The sample is a pending row: the compiler has not printed
    /// the diagnostic the page shows yet — or printed a refusal in its
    /// place — and the row's flip is what makes the comparison due.
    /// Reported by name, never skipped silently, like every other
    /// pending line.
    Pending,
    /// No `fail(…)` sample with that id ran at all.
    NothingRan,
    /// The compiler printed something else.
    Drifted,
}

fn diagnostic_verdict(is_pending: bool, captured: Option<&str>, shown: &str) -> DiagVerdict {
    match (is_pending, captured) {
        (true, _) => DiagVerdict::Pending,
        (false, None) => DiagVerdict::NothingRan,
        (false, Some(actual)) if normalize(shown) == normalize(actual) => DiagVerdict::Matches,
        (false, Some(_)) => DiagVerdict::Drifted,
    }
}

fn check_snapshot(root: &Path, id: &str, diag: &str, bless: bool) -> Result<SnapshotResult> {
    let dir = root.join("snapshots/diagnostics");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.txt", id.replace('/', "__")));
    let body = format!("{}\n", normalize(diag));
    match std::fs::read_to_string(&path) {
        Ok(existing) if existing == body => Ok(SnapshotResult::Ok),
        Ok(_) if bless => {
            std::fs::write(&path, body)?;
            Ok(SnapshotResult::Blessed)
        }
        Ok(_) => Ok(SnapshotResult::Mismatch(format!(
            "diagnostic drifted from reviewed snapshot {} — if the compiler's \
             wording changed on purpose, re-run with --bless and review the diff",
            path.display()
        ))),
        Err(_) if bless => {
            std::fs::write(&path, body)?;
            Ok(SnapshotResult::Blessed)
        }
        Err(_) => Ok(SnapshotResult::Mismatch(format!(
            "no reviewed snapshot at {} — run `cargo xtask samples --bless` \
             and commit the reviewed file",
            path.display()
        ))),
    }
}

// ---------------------------------------------------------------- export

/// Build the corpus-export tree wolf-lang's runner can consume
/// (`samples/export/corpus/book/`): every corpus root and member
/// verbatim (their headers are already the style work), plus the extracted
/// book samples with measured `phase:` headers. The CI job uploads
/// this tree; the sync PR into wolf-lang `corpus/book/` consumes it.
fn export_corpus(
    root: &Path,
    samples: &[Sample],
    phases: &BTreeMap<String, String>,
) -> Result<usize> {
    let export = root.join("samples/export/corpus/book");
    let _ = std::fs::remove_dir_all(&export);
    std::fs::create_dir_all(&export)?;
    let mut count = 0usize;

    // Corpus files: verbatim, structure preserved (members included so
    // multi-file packages stay whole).
    let base = root.join("principles/exercises");
    let mut lu_files = Vec::new();
    walk(&base, &mut |p| {
        if p.extension().and_then(|e| e.to_str()) == Some("lu") {
            lu_files.push(p.to_path_buf());
        }
    })?;
    // The one-machine corpus files stay home. wolf-lang's runner is the
    // compiler's, and these are the programs the compiler declines;
    // shipping them over as `run(…)` would hand that corpus a claim its
    // own machine cannot meet, which is the defect
    // `principles/TWO-MACHINES.md` exists to stop making. A package's
    // members go with its root, so the unit skipped is the directory.
    let mut home: std::collections::BTreeSet<PathBuf> = Default::default();
    for f in &lu_files {
        let source = std::fs::read_to_string(f)?;
        let stays = parse_lu_header(&source)
            .ok()
            .and_then(|h| h.check)
            .is_some_and(|c| c.corpus_directive().is_none());
        if stays {
            home.insert(f.parent().unwrap().to_path_buf());
        }
    }
    let mut kept_home = 0usize;
    for f in &lu_files {
        if home.contains(f.parent().unwrap()) {
            kept_home += 1;
            continue;
        }
        let rel = f.strip_prefix(&base).unwrap();
        let dst = export.join("exercises").join(rel);
        std::fs::create_dir_all(dst.parent().unwrap())?;
        std::fs::copy(f, &dst)?;
        count += 1;
    }
    if kept_home > 0 {
        println!(
            "samples: {kept_home} corpus file(s) held back from the export — one-machine \
             directives the other runner cannot spell (principles/TWO-MACHINES.md)"
        );
    }

    // Book-extracted samples, phase header refined by measurement.
    for s in samples {
        let Origin::Book { .. } = &s.origin else {
            continue;
        };
        // A check wolf-lang's runner cannot spell does not travel.
        if s.check.corpus_directive().is_none() {
            continue;
        }
        let src = s.dir.join(&s.file_name);
        let text = std::fs::read_to_string(&src)?;
        let text = match phases.get(&s.id) {
            Some(phase) => text.replace("//! phase: run\n", &format!("//! phase: {phase}\n")),
            None => text,
        };
        // The warning ledger travels with the sample: wolf-lang's
        // runner reads the same key (`//! warns:`, wolf-lang `5fb500e`) and holds the
        // file to it, so a book block that asserts a warning is
        // asserted there too rather than arriving as a file that must
        // run warning-clean.
        let text = if s.warns.is_empty() {
            text
        } else {
            text.replacen(
                "//! phase:",
                &format!("//! warns: {}\n//! phase:", s.warns.join(", ")),
                1,
            )
        };
        let dst = export.join(&s.id).with_extension("lu");
        std::fs::create_dir_all(dst.parent().unwrap())?;
        std::fs::write(&dst, text)?;
        count += 1;
    }
    Ok(count)
}

// -------------------------------------------------------------- selftest

/// The other direction, which is the one that matters for a directive
/// this weak: a program that genuinely COMPILES and genuinely dies
/// nonzero must be ACCEPTED by `run(exit=nonzero)`. A guard that
/// rejects everything would pass the two planted cases above and be
/// worthless, which is the failure mode a planted-defect suite cannot
/// see on its own. The two machines answer this program with different
/// numbers on purpose — that is the whole point of the directive — so
/// the assertion is that both are credited anyway.
fn selftest_nonzero_true(root: &Path, tools: &Tools, caught: &mut usize) -> Result<()> {
    let dir = root.join("samples/selftest/nonzero-true");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    let source = "fn main() -> !int {\n    Bad\n}\n";
    std::fs::write(dir.join("nonzero-true.lu"), source)?;
    let sample = Sample {
        id: "selftest/nonzero-true".to_string(),
        dir,
        file_name: "nonzero-true.lu".to_string(),
        check: Check::RunNonzero { stdout: None },
        origin: Origin::Corpus,
        warns: Vec::new(),
    };
    let outcome = execute(tools, &sample)?;
    if !outcome.passed {
        bail!(
            "self-test FAILED: a TRUE run(exit=nonzero) program was rejected — {}",
            outcome.detail
        );
    }
    println!("samples: self-test run(exit=nonzero) credits a program that really dies nonzero");
    *caught += 1;
    Ok(())
}

/// wolf-book#61's guard on the guard: the graduation probe, in BOTH
/// directions, because it is the one check whose failure mode is
/// silence. `compiler_still_declines` now reads the record's verdict
/// (`[proto.record.pass]`) where it used to reconstruct the answer
/// from two proxies, and a probe that is wrong in the lenient
/// direction reports a flip that has not happened, while one wrong in
/// the strict direction goes on reporting nothing forever — which is
/// exactly the shape `samples-pending.toml` and `lupin-run(…)` exist
/// to stop. So: a `lupin-run(…)` fence on a program the compiler SERVES
/// must report a graduation, and the same fence on a program the
/// compiler DECLINES must not.
fn selftest_graduation_probe(root: &Path, tools: &Tools, caught: &mut usize) -> Result<()> {
    let base = root.join("samples/selftest/graduation");
    let _ = std::fs::remove_dir_all(&base);
    let cases: [(&str, &str, bool); 2] = [
        (
            // Served: a plain program with nothing one-machine about
            // it. Declared `lupin-run(…)` anyway, which is the stale
            // fence a flip is supposed to name.
            "served",
            "fn main() -> !int {\n    print(\"served\")\n    0\n}\n",
            true,
        ),
        (
            // Declined: a borrow expression, which the compiler holds
            // legal and will not lower (`cannot compile this yet —
            // borrow expressions`). No flip is owed.
            "declined",
            "struct Doc { title: str }\nfn ref_out(d: Doc) -> Doc { &d }\nfn main() -> !int {\n    let d = Doc { title: \"regions\" }\n    let e = ref_out(d)\n    print(\"{e.title}\")\n    0\n}\n",
            false,
        ),
    ];
    for (name, source, expect_flip) in cases {
        let dir = base.join(name);
        std::fs::create_dir_all(&dir)?;
        let file = format!("{name}.lu");
        std::fs::write(dir.join(&file), source)?;
        let sample = Sample {
            id: format!("selftest/graduation-{name}"),
            dir,
            file_name: file,
            check: Check::LupinRun {
                exit: 0,
                stdout: None,
            },
            origin: Origin::Corpus,
            warns: Vec::new(),
        };
        let outcome = execute(tools, &sample)?;
        let flipped = outcome.graduates.is_some();
        if flipped != expect_flip {
            bail!(
                "self-test FAILED: the graduation probe {} a flip on the `{name}` program \
                 (it should {})",
                if flipped { "reported" } else { "reported no" },
                if expect_flip { "have" } else { "not have" },
            );
        }
        println!(
            "samples: self-test graduation probe is right about the `{name}` program \
             (flip: {flipped})"
        );
        *caught += 1;
    }
    Ok(())
}

/// The acceptance demonstration: a deliberately-broken sample must
/// fail. Four breakages, one per checker lane, and the fourth is the
/// wolf-book#10 rule — a `run(…)` fence on a program only one machine serves
/// is a broken sample, not a green one.
fn selftest(root: &Path, tools: &Tools) -> Result<()> {
    let dir = root.join("samples/selftest");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;

    let cases: Vec<(&str, &str, Check)> = vec![
        (
            "wrong-stdout.lu",
            "fn main() -> !int {\n    print(\"hello, wolf\")\n    0\n}\n",
            Check::Run {
                exit: 0,
                stdout: Some("goodbye, wolf".into()),
            },
        ),
        (
            "wrong-exit.lu",
            "fn main() -> !int {\n    0\n}\n",
            Check::Run {
                exit: 7,
                stdout: None,
            },
        ),
        (
            "wrong-code.lu",
            "struct P { a: str, b: str }\nfn take_it(take s: str) -> str { s }\nfn main() -> !int {\n    var p = P { a: \"x\", b: \"y\" }\n    let q = take_it(take p.a)\n    let r = p.a\n    print(\"{q} {r}\")\n    0\n}\n",
            Check::Fail {
                code: "E9999".into(),
            },
        ),
        (
            // A comptime fold: the compiler evaluates it and prints
            // 285; lupin declines `comptime fn` by design, and has
            // since the namespace was reserved. Declared `run(…)` — a
            // claim about both machines — it must fail, because one of
            // them did not meet it. This is the wolf-book#9 shape with
            // the machines swapped, and it is the case the rig had no
            // way to catch before principles/TWO-MACHINES.md.
            "one-machine.lu",
            "comptime fn sum_squares(n: int) -> int {\n    var acc = 0\n    var i = 1\n    while i <= n {\n        acc += i * i\n        i += 1\n    }\n    acc\n}\nfn main() -> !int {\n    const T = sum_squares(9)\n    print(\"{T}\")\n    0\n}\n",
            Check::Run {
                exit: 0,
                stdout: Some("285".into()),
            },
        ),
        (
            // The hole that ate four pin bumps. `wolf run` exits
            // 1 when the PACKAGE DOES NOT COMPILE, which is the same 1
            // a program that ran and returned an error exits with, so a
            // `run(exit=1)` fence was satisfied by a program the
            // compiler never built. Two real samples were living on it
            // (`book/ch15/s5`, `ch15/ex15-2`), green from wolf-book#10 to
            // v0.2.12 while `wolf run` answered E0402 at them.
            "never-compiled.lu",
            "fn main() -> !int {\n    let x: int = \"not an int\"\n    Bad\n}\n",
            Check::Run {
                exit: 1,
                stdout: None,
            },
        ),
        (
            // The same plant against the weaker directive, because
            // `run(exit=nonzero)` is the one that would be worthless
            // without the guard: a package that does not compile dies
            // nonzero too, so this case is the reason the check lives
            // inside `meets_nonzero` and not beside it.
            "never-compiled-nonzero.lu",
            "fn main() -> !int {\n    let x: int = \"not an int\"\n    Bad\n}\n",
            Check::RunNonzero { stdout: None },
        ),
        (
            // wolf-book#61's third plant, and the branch that did not exist
            // before `[conf.exit]` did. A REFUSAL is 4, not 2, and 4 is
            // nonzero: until wolf-lang#427 the compiler spelled both 1, and the
            // grep this rig used to tell them apart matched the
            // rejection's prose and never a refusal at all. So the
            // retired workaround had a hole exactly here.
            //
            // The program is `one-machine.lu` again — a `comptime fn`,
            // which the COMPILER evaluates and the INTERPRETER declines
            // by design — under the weaker directive. lupin exits 4 and
            // nothing ran, so `run(exit=nonzero)` must not credit it.
            // It is the interpreter's side deliberately: on the
            // compiler's side a refusal is caught one step earlier, by
            // `refusal()` reading the driver's "cannot compile this
            // yet" line, so `meets_nonzero`'s reserved-4 branch is
            // reachable only for lupin — said here rather than left for
            // someone to discover, because an unreachable branch that
            // nobody names is the thing this file keeps being wrong
            // about.
            "refused-nonzero.lu",
            "comptime fn sum_squares(n: int) -> int {\n    var acc = 0\n    var i = 1\n    while i <= n {\n        acc += i * i\n        i += 1\n    }\n    acc\n}\nfn main() -> !int {\n    const T = sum_squares(9)\n    print(\"{T}\")\n    Bad\n}\n",
            Check::RunNonzero { stdout: None },
        ),
    ];

    let mut broken_caught = 0;
    for (name, source, check) in cases {
        // One directory per case: files in one directory are one module
        //, so co-located selftest programs would collide on `main`.
        let case_dir = dir.join(name.trim_end_matches(".lu"));
        std::fs::create_dir_all(&case_dir)?;
        std::fs::write(case_dir.join(name), source)?;
        let sample = Sample {
            id: format!("selftest/{name}"),
            dir: case_dir,
            file_name: name.to_string(),
            check,
            origin: Origin::Corpus,
            warns: Vec::new(),
        };
        let outcome = execute(tools, &sample)?;
        if outcome.passed {
            bail!("self-test FAILED: deliberately-broken sample {name} passed its directive");
        }
        println!("samples: self-test caught {name}: {}", outcome.detail);
        broken_caught += 1;
    }
    selftest_nonzero_true(root, tools, &mut broken_caught)?;
    selftest_graduation_probe(root, tools, &mut broken_caught)?;
    selftest_corpus_console(root, tools, &mut broken_caught)?;
    selftest_warns(root, tools, &mut broken_caught)?;
    selftest_declined(root, &mut broken_caught)?;
    println!("samples: self-test ok — {broken_caught}/14 deliberate breakages caught");
    Ok(())
}

/// The sixth breakage, wolf-book#21's: a fence that declares a warning
/// the compiler does not print. Two-sided like the console one — the
/// TRUE declaration must hold on a program that warns, and the planted
/// one must be reported — because a ledger that failed everything would
/// be as useless as one that failed nothing.
fn selftest_warns(root: &Path, tools: &Tools, caught: &mut usize) -> Result<()> {
    let dir = root.join("samples/selftest/warns");
    let _ = std::fs::remove_dir_all(&dir);
    let warning_program = "fn main() -> !int {\n    let ch = channel[int](1)\n    ch.send(1)\n    let v = ch.recv() else 0\n    print(\"{v}\")\n    0\n}\n";
    let clean_program = "fn main() -> !int {\n    print(\"quiet\")\n    0\n}\n";
    let sample = |name: &str, source: &str, warns: &[&str]| -> Result<Sample> {
        let case_dir = dir.join(name);
        std::fs::create_dir_all(&case_dir)?;
        std::fs::write(case_dir.join(format!("{name}.lu")), source)?;
        Ok(Sample {
            id: format!("selftest/warns/{name}"),
            dir: case_dir,
            file_name: format!("{name}.lu"),
            check: Check::Run {
                exit: 0,
                stdout: None,
            },
            origin: Origin::Corpus,
            warns: warns.iter().map(|w| w.to_string()).collect(),
        })
    };
    let truthful = sample("truthful", warning_program, &["W0601"])?;
    if let Some(msg) = warning_verdict(tools, &truthful)? {
        bail!("self-test FAILED: a TRUE warns(W0601) declaration was reported — {msg}");
    }
    println!("samples: self-test warning ledger holds a true warns(W0601)");
    let planted = sample("planted", clean_program, &["W0601"])?;
    match warning_verdict(tools, &planted)? {
        Some(msg) => {
            println!("samples: self-test caught planted warns(W0601): {msg}");
            *caught += 1;
        }
        None => bail!(
            "self-test FAILED: warns(W0601) on a program that prints no warning was not \
             reported"
        ),
    }
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

/// The seventh breakage, wolf-book#29's: the declined ledger, planted
/// in both directions against the ledger the book actually ships.
///
/// A gate that only failed the missing row would let the file rot the
/// other way — twenty rows explaining twenty holes, one of which closed
/// three pins ago and nobody deleted. That is the failure mode
/// `samples-pending.toml` and `samples-os.toml` were both given a FLIP
/// for, and it is the more likely one here, because closing a hole is
/// somebody's good news and deleting a row is nobody's job.
///
///   1. a declined block with no row is reported;
///   2. a row whose block REPLAYS is reported as stale.
///
/// Both run against the shipped `samples-declined.toml`, so a file that
/// went empty or unparseable fails here rather than passing quietly.
fn selftest_declined(root: &Path, caught: &mut usize) -> Result<()> {
    let ledger = crate::declined::Ledger::load(root)?;
    let first = ledger
        .rows()
        .first()
        .map(|r| r.block.clone())
        .context("samples-declined.toml holds no rows — the self-test has nothing to plant against; if the corpus really replays everything now, delete this check in the same commit")?;

    let orphan = "principles/exercises/ch00/EXERCISES.md:1".to_string();
    let hole = crate::declined::audit(&ledger, &[(orphan.clone(), "planted".into())], &[]);
    if hole.len() != 1 || !hole[0].contains(&orphan) {
        bail!(
            "self-test FAILED: a declined corpus block with no row in \
             samples-declined.toml was not reported — {hole:?}"
        );
    }
    println!("samples: self-test caught an undeclared corpus decline: {orphan}");
    *caught += 1;

    let stale = crate::declined::audit(&ledger, &[], std::slice::from_ref(&first));
    if stale.len() != 1 || !stale[0].contains("stale") {
        bail!(
            "self-test FAILED: samples-declined.toml declares {first} unreplayable and a \
             run that REPLAYED it was not reported as stale — {stale:?}"
        );
    }
    println!("samples: self-test holds the declined ledger the other way too: a row whose block replays is stale");
    Ok(())
}

/// The fifth breakage, and the one wolf-book#24 asks for: a transcript
/// in the EXERCISE CORPUS that does not say what the tool says.
///
/// The hole this lane closes was never "the checker is wrong"; it was
/// that nothing looked. So the demonstration has to be two-sided — a
/// lane that reported everything would be as useless as one that
/// reported nothing — and both sides run here against the pinned
/// interpreter, on a solution planted for the purpose:
///
///   1. the RIGHT transcript replays and is counted;
///   2. one word changed in it is reported as drift.
///
/// wolf-book#7's planted defect is the model: plant it in the rig, in
/// a test, rather than waiting for the book to rot into one.
fn selftest_corpus_console(root: &Path, tools: &Tools, caught: &mut usize) -> Result<()> {
    let dir = root.join("samples/selftest/corpus-console");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    std::fs::write(
        dir.join("ex-selftest.lu"),
        "//! check: run(exit=0, stdout=\"planted\")\nfn main() -> !int {\n    print(\"planted\")\n    0\n}\n",
    )?;
    let block = |text: &str| ConsoleBlock {
        stem: "exercises-selftest".to_string(),
        md: dir.join("EXERCISES.md"),
        line: 1,
        text: text.to_string(),
        program: None,
        from: None,
        fixture: None,
        corpus_dir: Some(dir.clone()),
    };
    let programs = BTreeMap::new();
    let os = crate::oslane::Ledger::load(root)?;

    let no_pending = BTreeMap::new();
    let truthful = block("$ lupin ex-selftest.lu\nplanted\n");
    let report = crate::console::check(root, tools, &[truthful], &programs, &os, &no_pending)?;
    if report.corpus_checked != 1 || !report.failures.is_empty() {
        bail!(
            "self-test FAILED: a TRUE corpus transcript did not replay clean — \
             {} checked, {} skipped, failures {:?}",
            report.corpus_checked,
            report.corpus_skipped.len(),
            report.failures
        );
    }
    println!("samples: self-test corpus console lane replays a true transcript");

    let planted = block("$ lupin ex-selftest.lu\nplainted\n");
    let report = crate::console::check(root, tools, &[planted], &programs, &os, &no_pending)?;
    if report.failures.len() != 1 {
        bail!(
            "self-test FAILED: a corpus transcript that misquotes the interpreter by one \
             letter was not reported — failures {:?}, {} skipped",
            report.failures,
            report.corpus_skipped.len()
        );
    }
    println!(
        "samples: self-test caught corpus-console drift: {}",
        report.failures[0].lines().next().unwrap_or_default()
    );
    *caught += 1;
    selftest_pending_console(root, tools, &os, caught)?;
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

/// wolf-book#69's two-sided plant for the book console lane. A block beside a
/// program that is on `samples-pending.toml` prints the transcript a
/// future pin produces, so the pinned tools cannot match it: it must be
/// reported PENDING by name and never red. The same block beside the
/// same program with NO row must be red, or the pending line would be a
/// way to quiet the runner.
fn selftest_pending_console(
    root: &Path,
    tools: &Tools,
    os: &crate::oslane::Ledger,
    caught: &mut usize,
) -> Result<()> {
    let program = "fn main() -> !int {\n    print(\"today\")\n    0\n}\n".to_string();
    let mut programs = BTreeMap::new();
    programs.insert("book/selftest/s1".to_string(), program.clone());
    let block = ConsoleBlock {
        stem: "selftest-pending".to_string(),
        md: root.join("samples/selftest/pending.md"),
        line: 1,
        text: "$ lupin s1.lu\ntomorrow\n".to_string(),
        program: Some(program),
        from: None,
        fixture: None,
        corpus_dir: None,
    };
    let mut pending = BTreeMap::new();
    pending.insert(
        "book/selftest/s1".to_string(),
        "planted blocker".to_string(),
    );
    let report = crate::console::check(
        root,
        tools,
        std::slice::from_ref(&block),
        &programs,
        os,
        &pending,
    )?;
    if report.pending.len() != 1 || !report.failures.is_empty() || report.checked != 0 {
        bail!(
            "self-test FAILED: a console block beside a PENDING sample was not reported \
             pending — pending {:?}, failures {:?}, checked {}",
            report.pending,
            report.failures,
            report.checked
        );
    }
    println!("samples: self-test pending console block reported by name, not compared");
    let none = BTreeMap::new();
    let report = crate::console::check(root, tools, &[block], &programs, os, &none)?;
    if report.failures.len() != 1 {
        bail!(
            "self-test FAILED: the same block with NO pending row was not red — \
             failures {:?}",
            report.failures
        );
    }
    println!(
        "samples: self-test caught the pending-console plant without its row: {}",
        report.failures[0].lines().next().unwrap_or_default()
    );
    *caught += 1;
    Ok(())
}

/// The per-host raw decline count (wolf-book#49). The declared-row line
/// above is the same on every host; this one is not, because a block the
/// unix lane replays is OFF-LANE on windows and a DECLINED block can
/// classify OFF-LANE before the corpus admission rule is reached. Prose
/// used to carry these numbers and went stale; the log carries them now.
fn raw_decline_line(host: &str, declined: usize, off_lane: usize) -> String {
    format!(
        "samples: corpus console declines on {host}: {declined} DECLINED + {off_lane} OFF-LANE \
         = {} raw (wolf-book#49)",
        declined + off_lane
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host_graduation_fixture() -> (Check, Outcome, crate::oslane::Refusal) {
        let text = "a task live: unsupported\nevery task joined: unsupported\n";
        let row = crate::oslane::Refusal {
            id: "book/ch34/s14".into(),
            os: "windows".into(),
            exit: 0,
            stdout: Some(text.into()),
            stderr: String::new(),
            retires: "a Windows fork".into(),
            note: "The program handles both unsupported rows.".into(),
        };
        let outcome = Outcome {
            passed: true,
            detail: String::new(),
            exit: Some(0),
            stdout: text.into(),
            stderr: String::new(),
            diagnostic: None,
            phase_reached: None,
            graduates: Some(Graduation {
                detail: "lupin exits 0 on the handled Windows row".into(),
                observed: Some(MachineRun {
                    code: Some(0),
                    stdout: text.into(),
                    stderr: String::new(),
                }),
            }),
        };
        (
            Check::WolfRun {
                exit: 0,
                stdout: None,
            },
            outcome,
            row,
        )
    }

    #[test]
    fn exact_declared_host_graduation_holds() {
        let (check, outcome, row) = host_graduation_fixture();
        assert!(declared_host_graduation(&check, "windows", &outcome, &row));
        // A two-machine fence and a declaration without stdout get no exception.
        assert!(!declared_host_graduation(
            &Check::Run {
                exit: 0,
                stdout: None
            },
            "windows",
            &outcome,
            &row
        ));
        let mut row = row;
        row.stdout = None;
        assert!(!declared_host_graduation(&check, "windows", &outcome, &row));
    }

    #[test]
    fn host_graduation_rejects_one_byte_drift() {
        let (check, outcome, mut row) = host_graduation_fixture();
        row.stdout.as_mut().unwrap().push('x');
        assert!(!declared_host_graduation(&check, "windows", &outcome, &row));
    }

    #[test]
    fn host_graduation_is_scoped_to_named_host() {
        let (check, outcome, row) = host_graduation_fixture();
        assert!(!declared_host_graduation(&check, "linux", &outcome, &row));
        assert!(!declared_host_graduation(&check, "macos", &outcome, &row));
    }

    #[test]
    fn plain_passing_refusal_without_probe_still_flips() {
        let (check, mut outcome, row) = host_graduation_fixture();
        outcome.graduates = None;
        assert!(outcome.passed && !declared_host_graduation(&check, "windows", &outcome, &row));
    }

    #[test]
    fn host_graduation_requires_both_exact_statuses_and_streams() {
        for field in 0..6 {
            let (check, mut outcome, row) = host_graduation_fixture();
            match field {
                0 => outcome.exit = Some(1),
                1 => outcome.stdout.push('x'),
                2 => outcome.stderr.push('x'),
                3 => {
                    outcome
                        .graduates
                        .as_mut()
                        .unwrap()
                        .observed
                        .as_mut()
                        .unwrap()
                        .code = Some(1)
                }
                4 => outcome
                    .graduates
                    .as_mut()
                    .unwrap()
                    .observed
                    .as_mut()
                    .unwrap()
                    .stdout
                    .push('x'),
                _ => outcome
                    .graduates
                    .as_mut()
                    .unwrap()
                    .observed
                    .as_mut()
                    .unwrap()
                    .stderr
                    .push('x'),
            }
            assert!(
                !declared_host_graduation(&check, "windows", &outcome, &row),
                "field {field}"
            );
        }
    }

    // --- diagnostic,from(…) beside a pending row -----------------

    #[test]
    fn a_pending_sample_s_diagnostic_block_is_reported_not_compared() {
        // The compiler answered a refusal (or nothing) where the page
        // shows the diagnostic a future pin prints: named, not red.
        assert_eq!(
            diagnostic_verdict(true, None, "error[E0801]: …"),
            DiagVerdict::Pending
        );
        assert_eq!(
            diagnostic_verdict(true, Some("unsupported"), "error[E0801]: …"),
            DiagVerdict::Pending
        );
    }

    #[test]
    fn a_live_sample_s_diagnostic_block_is_held_to_the_run() {
        assert_eq!(
            diagnostic_verdict(false, None, "error[E0801]: …"),
            DiagVerdict::NothingRan
        );
        assert_eq!(
            diagnostic_verdict(false, Some("error[E0801]: x"), "error[E0801]: x"),
            DiagVerdict::Matches
        );
        assert_eq!(
            diagnostic_verdict(false, Some("error[E0801]: y"), "error[E0801]: x"),
            DiagVerdict::Drifted
        );
    }

    #[test]
    fn raw_decline_line_sums_both_kinds_and_names_the_host() {
        assert_eq!(
            raw_decline_line("windows", 11, 15),
            "samples: corpus console declines on windows: 11 DECLINED + 15 OFF-LANE = 26 raw \
             (wolf-book#49)"
        );
        assert_eq!(
            raw_decline_line("macos", 18, 0),
            "samples: corpus console declines on macos: 18 DECLINED + 0 OFF-LANE = 18 raw \
             (wolf-book#49)"
        );
    }

    /// The bug that cancelled two CI lanes at their 60-minute ceiling.
    /// A child that leaves a grandchild holding the pipes must still
    /// TIME OUT: `read_to_end` returns when the write end closes, and a
    /// killed child's grandchild has not closed it. Before the fix the
    /// runner joined those readers and hung forever.
    #[cfg(unix)]
    #[test]
    fn a_surviving_grandchild_does_not_hang_the_runner() {
        let scratch = tempfile::tempdir().unwrap();
        let pid_file = scratch.path().join("grandchild.pid");
        let mut cmd = Command::new("sh");
        // The backgrounded `sleep` inherits stdout and outlives `sh`.
        // Record its pid independently of the pipes that it keeps open.
        cmd.arg("-c")
            .arg("sleep 45 & echo $! > \"$1\"; wait")
            .arg("grandchild-cleanup")
            .arg(&pid_file);
        let started = Instant::now();
        let r = run_within(cmd, Duration::from_secs(2));
        assert!(r.is_err(), "expected a timeout, got {r:?}");
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "timed out but only after {:?} — the readers are blocking again",
            started.elapsed()
        );
        let grandchild = std::fs::read_to_string(pid_file)
            .unwrap()
            .trim()
            .parse::<u32>()
            .expect("the fixture recorded its grandchild pid")
            .to_string();
        // Returning promptly is not enough: a wrong group operand used
        // to leave this process alive and pass only on the pipe drains.
        // Give init time to reap the orphan after the whole group dies.
        let reaped_by = Instant::now() + Duration::from_secs(5);
        loop {
            let alive = Command::new("kill")
                .args(["-0", "--", &grandchild])
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .expect("the grandchild existence check runs")
                .success();
            if !alive {
                break;
            }
            assert!(
                Instant::now() < reaped_by,
                "grandchild {grandchild} survived timeout cleanup"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn ownership_lint_catches_each_annotation() {
        assert_eq!(
            ownership_annotations("fn grow(mut xs: List[int]) { xs.push(7) }\n"),
            vec!["mut"]
        );
        assert_eq!(
            ownership_annotations("let a = adopt(take p.lead)\n"),
            vec!["take"]
        );
        assert_eq!(
            ownership_annotations("region scratch { }\n"),
            vec!["region"]
        );
        assert_eq!(
            ownership_annotations("let s = shared[Doc](d)\n"),
            vec!["shared"]
        );
    }

    #[test]
    fn ownership_lint_ignores_lookalike_identifiers() {
        // `taken` is a live identifier in chapter 5's top-2 scan, and a
        // substring match would fail the chapter for spelling.
        let program =
            "var taken = List[str]()\nlet mutation = 1\nlet regions = 2\nlet sharedness = 3\n";
        assert!(ownership_annotations(program).is_empty());
    }

    #[test]
    fn ownership_lint_reports_every_token_present() {
        let hits = ownership_annotations("fn f(mut x: int) { take y }\n");
        assert_eq!(hits, vec!["mut", "take"]);
    }

    #[test]
    fn ownership_lint_allows_the_write_marked_receiver() {
        // `(mut xs).push(…)` is mandatory on both machines at the
        // pin (wolf E0804 statically, lupin trap(exclusivity) at run
        // time), so Part 1 carries exactly this form and no other.
        assert!(ownership_annotations("(mut names).push(\"ada\")\n").is_empty());
        assert!(ownership_annotations("let last = (mut cents).pop()\n").is_empty());
        // The declaration mode is still an annotation: its paren group
        // is not called through.
        assert_eq!(
            ownership_annotations("fn grow(mut xs: List[int]) { (mut xs).push(7) }\n"),
            vec!["mut"]
        );
        // A bare parenthesized mode with no receiver call stays caught.
        assert_eq!(ownership_annotations("f(mut x)\n"), vec!["mut"]);
    }

    #[test]
    fn ownership_lint_allows_the_take_combinator() {
        // Chapter 5 prints reports/05's combinator chain, where `take` is
        // an iterator method. Position is what tells the two apart.
        let chain = "for (k, n) in totals.pairs().sorted_by(fn(a, b) b.1 <=> a.1).take(1) {}\n";
        assert!(ownership_annotations(chain).is_empty());
        assert_eq!(
            ownership_annotations("let a = adopt(take p.lead)\n"),
            vec!["take"]
        );
    }
}
