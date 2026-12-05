# EXERCISES-PENDING.md — the pending manifest

The ledger model, applied to homework: every exercise below has its
full stem and its solution prose in its chapter file, and — wherever
the solution is a program — a directive-headed `.lu` on disk stating
the expected outcome. None of them is green today, and none is claimed
to be. The day a blocking feature lands, its exercises join the CI run
their headers already describe; until then this manifest is the honest
list. No aspirational green.

Note for the compiler track: the whole corpus — 272 directive-headed
`.lu` files under `principles/exercises/`, runnable and pending alike —
is a seed farm for the toolchain's corpus and fuzz harnesses. The
pending files are the most valuable seeds: each one encodes an expected
verdict for a feature that does not exist yet.

## Entries

| exercise | expected (directive) | blocker | owner |
|---|---|---|---|
| 7-5 (static half) | `fail(E1003)` | borrow-escape checking reaches no static verdict: wolf 0.2.21 answers «borrow expressions» at `resolve`, lupin 0.1.44 runs it (wolf-book#70, unchanged since wolf-book#63) | the channels-select work, then the tier0-exclusivity work |
| 8-7 | `run(exit=0, stdout="c a")` | two blockers, one per machine (wolf-book#61's bisection, unchanged at wolf-book#63, wolf-book#64 and wolf-book#65; at wolf-book#70 the whole program answers both halves in the same words on wolf 0.2.21 / lupin 0.1.44): `pool[h].next = k` runs on wolf and is `[type.map.key]` `unsupported` on lupin; `while cur != tail` runs on lupin and is "no `Eq` for these this edition" on wolf | wolf-book#60 |
| 5-8 | `run(exit=0, stdout="marmot 5")` (goal) | std roots are configured for both tools. wolf 0.2.36 rejects the comparator with E0401 and `.take(1)` with E0403; lupin 0.1.58 reaches the comparator and refuses its non-bool condition. A bool-comparator probe then reaches the separate `take` refusal. | wolf-book#58 (exercise rewrite) |
| 17-6 | `run(exit=0)` | `--chaos` fault injection at declared effect points — and with it §17.3 of chapter 17, which is why this stem is written and **not printed** (TOC.md §Deltas, the chapters 14–17 pass) | the deterministic-scheduler work |
| 20-5 (was 19-1 until `0f153cd`) | a static rejection for the body, its code unassigned; the file reads `fail(E0817)` today (wolf-book#71: since wolf 0.2.22 the attribute itself is refused by name, «`noalloc` is not implemented yet»; since lupin 0.1.46 the interpreter refuses it by name too, E0817, where 0.1.45 read no attribute and printed `3`) | perf-contract verification (I15, wolf-lang#180) | the WIR fact sprints |
| 21-8 | none — measurement exercise | bench rigs and CI perf gates | the perf-validation work |
| 23-7 | none — workflow exercise | script-mode dependency resolution | the package-manager work with the driver-v0 work |
| B-10 | none — the absence is the exercise | `race` needs the dynamic race machine observing a real conflict; `alloc-contract` needs the wolf_rt quarantine allocator | the deterministic-scheduler work; the memory-conformance work / wolf_rt |

## Current std staging measurement

With the matching std tree beside both pinned binaries, 5-8 no longer
has a missing-root blocker. Its code remains pending: `sorted_by` takes
a bool comparator, while the exercise returns an int, and `take` is not
a method. The compiler reports E0401 and E0403; lupin reaches the
comparator and exits 4 with its non-bool-condition refusal. The expected
`marmot 5` in the header is the exercise's goal, not its current output.
The dated measurements below describe earlier configurations.

## What today's tools say

Recorded at authoring time (lupin 0.1.0, wolfc 0.0.1 debug), so the
flip is detectable: 5-8, 8-7, 13-1, 13-6 exit 4 `unsupported` with the
reason on stderr. 17-6: the flag is rejected. 19-1: `#[noalloc]` parses
and is not verified (true until wolf 0.2.22, which refuses the attribute
by name, E0817; see 20-5's row). 7-5: lupin reaches its dynamic verdict; wolfc
reports `unsupported` at resolve. The workflow entries (20-6, 21-8,
23-7) have no tool to run at all. Exercises whose stems
show a worked-example transcript (the ch20 bench-format set) label it
as a worked example in the stem itself; nothing in the corpus presents
invented output as a run.

## What the `2ee7d8f` pin bump did not move

Recorded because a bump is only honest if the rows that stayed are
checked rather than assumed. At wolf-lang's newest green trunk sha and
lupin v0.1.9 the runner reports five pendings and **zero flips**, and
each of the workflow rows was probed by hand: `par` is still absent from
both implementations (`nothing named 'par' is in scope`), so 13-1 and
13-6 hold and chapter 13 §13.1 stays vacant; `--chaos` is still
`unexpected argument` under lupin, so 17-6 stays unprinted and chapter 17
stays at three sections; `wolf bench` still answers `not yet`, so 19-1,
20-6 and 21-8 hold with chapters 19–21; and the ch05, ch07 and ch08 rows
are unmoved for the reasons their blockers name. Native concurrency and
the compiler's mid-end are what this bump brought, and neither of them is
what any of these rows is waiting on.

## What the wolf-book#59 pin bump moved (2026-09-17)

Two rows leave this table, as reported FLIPs, and they are the two the
file has carried longest. At **wolf 0.2.15 / lupin 0.1.37** `par` is
implemented on **both** machines, so 13-1 (`285`) and 13-6
(`2 match(es)`) run and are printed in §13.1 — the section they were
holding. `par` needs no std root, because it is the language's own
builtin (`[type.comb.builtin]`) rather than a `std.list` function;
lupin executes it sequentially and prints the same bytes, which
`[conc.task.par.order]` makes conforming rather than a shortfall.

wolf-lang#390 — the ruling this file's owner column has pointed at
since wolf-book#54, "implement `[conc.task.par]` or withdraw it" — is answered
by implementation and is closed.

**And 5-8's row changed meaning without moving**, which is the finding
worth keeping. Its blocker named the interpreter's std subset; the
interpreter is no longer what blocks it. Half of it is now this
repository's own gap (no std root for either tool, wolf-book#39) and
half of it is **unsatisfiable**: `.take(1)` names a function that
cannot exist, because `take` is a keyword. The pending mechanism
reports a feature LANDING as a flip and a feature being WITHDRAWN not
at all (wolf-book#52); this is a third shape — a row waiting on
something that was never possible — and it is wolf-book#58.

## The `0f153cd` re-draw (renumbers and one retirement, 2026-08-30)

Part 4's held pair was re-drawn at `0f153cd`: chapter 19 is now *Reading
the release tier* and chapter 20 is *Perf contracts* (the old ch19
subject, moved down one). Bookkeeping consequences, recorded so the
paragraphs above keep reading correctly as history:

- The contracts corpus moved whole from `principles/exercises/ch19/`
  to `principles/exercises/ch20/`, renumbered 19-x → 20-(x+4): the
  pending row above that older paragraphs call **19-1** is **20-5**
  now (same program, same directive, same blocker; still no
  samples-pending row because its program runs green — the
  pending-ness is the unverified attribute, not the run).
- The old ch20 bench-format set (20-1 … 20-8, seven prose stems and
  one spelunking run whose subject was the refusal itself) is
  RETIRED, not flipped: its chapter left the ToC with its instrument
  unshipped, and the two discipline stems that need no harness (old
  20-3 and 20-8) were re-homed into the new ch19 set as 19-3 and
  19-5, rewritten without the worked-example format (old 20-5's
  symmetric-noise argument survives as §19.3 prose). **20-6**, this
  table's old workflow row,
  retires with the set: it had no `.lu` and no samples-pending row,
  and the baseline-workflow exercise returns with the instrument and
  whatever chapter then teaches it.
- The new printed sets (19-1 … 19-5, 20-1 … 20-4) are green today;
  ex19-1.lu and ex20-1.lu join the corpus (189 → 191 directive-headed
  files).

## The `530ea21` ladder (2026-08-31)

The K&R program ladder grew the corpus 191 → 244 `.lu` files (45 new
exercises across chapters 1–9, 12–14, 16, 18 and 22, including the
ch22 multi-file tier's directories and one proof file, ch03's
`ex3-8b.lu`). No row above moved: every new sample runs green at the
pins on the lane its directive claims, no new pending rows were filed,
and the runner reported zero flips. The ch18 note in the index is
worth repeating here so nobody re-derives it: 18-3, 18-5 and 18-11
left this table at the chapters 22–25 pass, and at `530ea21` their master annotations caught
up — `· wolf`, real `wolf run` transcripts, no pending language.

## The `f0e2dd1` pattern trio (2026-09-01)

The pin move to wolf v0.2.2 / lupin 0.1.22 opened the region ledger and
the region cap, and two exercises cash that: 8-18 reads one region's
ledger four times and prints the RELATIONS the clause guarantees
(`[mem.region.account.1]` leaves the units a per-tier measured fact),
and 8-19 is the cap kata — measure the charge uncapped, then run the
same work at exactly the measured budget and one byte under it. The
corpus grows 248 → 250 `.lu` files. No row above moved, no new pending
rows were filed, and both run green at the pins on the lane their
directives claim.

The pin move to wolf v0.2.1 / lupin 0.1.20 made struct patterns and
product match arms legal, and three exercises cash that: 3-14
(FizzBuzz as one `match` over `(n % 3, n % 5)`), 7-19 (7-17's plane
geometry respelled with struct-pattern arms) and 13-11 (a substring
scan whose window is a slice of a *lent* byte view). The corpus grows
244 → 248 `.lu` files: the three solutions plus `ex3-14b.lu`, the
reordered-arms proof 3-14 sends the reader to. No row above moved, no
new pending rows were filed, and every one of the four runs green at
the pins on the lane its directive claims.

## Retired entries

A row leaves this table only when its feature lands and the runner
reports the FLIP. The removals so far, kept here so the ledger reads as
a history rather than a snapshot:

- **18-3**, **18-5**, **18-11** (`run(exit=0, …)`) — retired at the chapters 22–25 pass
  pin bump, all three as reported FLIPs. The comptime fold now reaches a
  running program: the compiler publishes its fold table to the lanes
  that execute, and `wolf run` prints the folded value for each of the
  three. lupin still declines `comptime fn` by design, so the three
  directives moved from `run(…)` to a new one, `wolf-run(…)`, which the
  book's runner executes under the compiler — the honest spelling for a
  program only one implementation runs. Chapter 18's ledger predicted
  exactly this fix; chapter 22 §22.3 is the section the same flip made
  writable.
- **22-7** (sketch) — retired at the chapters 22–25 pass's pin bump. The comptime registry
  is a real program now: four handler types, a table folded into a
  `const`, a witness that fails the build when the table is the wrong
  length. It is a `wolf-run(…)` sample for the same reason the ch18 three
  are.
- **24-6** (workflow) — retired at the chapters 22–25 pass's pin bump. Capability
  manifests and `wolf audit` ship: the exercise is a walkthrough with a
  real transcript (`wolf update`, then `wolf audit --ci` reporting
  `ACQUIRES capability `net`` and exiting 1) instead of a worked example
  in a pinned format. It carried no manifest row because it had no
  program; it still has no `.lu`, because the subject is a project rather
  than a file.
- **13-3** (`fail(E1101)`) and **16-9** (`fail(E1102)`) — retired at the
  The Part 5 pass's pin bump. Unsynchronized mutable capture across tasks and
  unsendable channel payloads are both static rejections in the compiler
  at this pin, with the diagnostics the two stems predicted: E1101 names
  all three fixes (channel, `Mutex` in a `when`, `par` with a
  reduction), and E1102 names all four admitted payload classes. Both
  exercises are now ordinary green samples with reviewed snapshots, and
  their solution transcripts in `principles/exercises/ch13/` and
  `principles/exercises/ch16/` show the real rejections instead of the
  honest-today runs they used to carry.
  At the 2026-08-11 bump the interpreter caught up: E1101, E1102 and E1103 are
  static rejections in *both* tools now, same codes, same spans. 13-3's
  second half was rewritten rather than re-blessed, because its subject
  was the differential — lupin used to run the racy program to exit 0
  with both increments lost — and the differential is gone. Its stem now
  asks about the one thing that still differs, which is how much output
  each tool gives for two offending spawns.

## Chapter 33 joins the corpus (2026-09-07)

`ex33-1.lu`, `ex33-2.lu`, `ex33-3.lu`, `ex33-4.lu` and `ex33-7.lu` join
the corpus (250 → 255 directive-headed files). None of them is pending
and none carries a manifest row: every one runs green under the pinned
interpreter, and each was also run under the compiler in an isolated
directory and agreed byte for byte. 33-5 and 33-6 carry prose solutions
and no program, which is the 30-6/30-7 shape.
