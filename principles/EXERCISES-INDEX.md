# EXERCISES-INDEX.md — the corpus ledger

Ledger of every exercise in the corpus: 354 total. The rows, the
type · checker column and the notes are hand-kept; the **tier column
and the totals line are generated** by `cargo xtask tiers` from each
exercise's `//! check:` head (ruling #40, wolf-book#43), and CI runs
`cargo xtask tiers --check`, so a hand-edited tier fails the build.
Every other figure on this page is held to the table under it by
`cargo xtask verify-docs` (wolf-book#40). The page said "generated"
for eleven bumps before bs61 and nothing generated it; at bs61 168 of
the 237 rows with a program said something other than what their
heads ask. Sources:
the exemplar batch in `principles/EXERCISES.md` §5 (26 exercises,
folded in unchanged) and the per-chapter files
`principles/exercises/chNN/EXERCISES.md` (+ `appx/` for the
appendix-adjacent sets). Tier meanings — `run (…)` names **the
machines CI executed the solution program on**, read off its head the
way the samples runner reads it: `run(…)` (and `ub(…)`) is both
machines, `run (wolf + lupin)`; `lupin-run(…)` is the interpreter
alone, `run (lupin)`; `wolf-run(…)`, `fail(…)` and `audit(…)` are the
compiler alone, `run (wolf)` — for a `fail(…)` file that is the
compiler's static verdict, the only one the runner asks for. An
exercise with two files (`ex9-7a.lu`, `ex9-7b.lu`) or a package
directory takes the union of their machines. `pending`: a program
whose directive the runner expects to fail today (`samples-pending.toml`),
or a stem with no program yet — see `EXERCISES-PENDING.md` for each
blocker and owner. `prose`: the solution is discussion, no program.
A row with no program on disk (prose, the REPL rows, transcripts
replayed against a fixture) keeps the tier written here; the generator
says how many — 108 at bs61.

Batches written and **not printed in their chapters**: ch17's 17-6, whose
section is held for want of fault injection (TOC.md §Deltas, bs07);
ch20's contracts nine (20-5 … 20-13, the old ch19 set renumbered at
the bs18 re-draw), which wait for the verifying compiler while their
chapter ships its printed four (the old ch20 bench-format eight are
retired, two re-homed as 19-3 and 19-5 —
EXERCISES-PENDING.md's re-draw note has the accounting); ch21's 21-4, 21-7 and 21-8, whose sections §21.3 and
§21.5 are held while the rest of that chapter ships
(`book/ch21.md`); ch23's 23-2, 23-3, 23-4 and 23-7, whose two sections
are held (`book/ch23.md`); ch25's eight, unprinted although §25.3
shipped at bs20, because every stem leans on a subject still held
(`book/ch25.md`; the masters' header has the accounting); ch07's 7-5,
whose static verdict does not exist on
either lane (`samples-pending.toml`); and ch05's 5-8, unprinted at bs11
because its whole subject is the combinator chain, and a stem cannot
carry a blocker note in a reader's text (TONE.md §Tense discipline).
All of them stay in the corpus so the day their surface lands the stems
and the sections arrive together. Two of them carry a `run` tier, not
`pending`, since bs61: 17-6's `run(exit=0)` and 20-5's `fail(E0817)`
are met by CI today, so the column says so; what keeps each unprinted
is its stem's subject, and EXERCISES-PENDING.md carries it. Two more are master-only by curation
rather than blockage, from the bs21 ladder: 2-15 (entab — the printed
page carries detab, the master holds the mirror) and 3-13 (a
`loop`/`break`-value drill beside §3.2's own example). **305 of the 354
are printed**, and
`cargo xtask verify-docs` fails the build if a printed stem has no
published solution.

ch18's 18-3, 18-5 and 18-11 are no longer pending. At the bs09 pin the
comptime fold reaches a running program, so all three are green samples —
under the *compiler*, via the `wolf-run(…)` directive the runner grew for
programs only one implementation executes. They are still not printed in
chapter 18, which is bs08's chapter and not bs09's footprint; the three
stems are ready and the section that wants them needs one sentence added.
Recorded here so the editing pass does not have to rediscover it.

Part 5's first three chapters are in the totals below, and so is ch30,
which shipped with its chapter; ch29's batch lands with its chapter. Chapter 31 — the solo — is absent *by
design*: it publishes milestone checkpoints, not exercises (EXERCISES.md
§4). Chapter 32, the coda, carries no batch.

One reading note for the two machine columns, since bs61 made them
mean different things on purpose. The checker tag beside the type
(`fingers · lupin`) is the stem's: which machine its answer is written
against and its transcripts show. The tier is the program's: which
machines CI ran it on. So `fingers · lupin` beside `run (wolf + lupin)`
is the ordinary case, not a contradiction — the page shows the
interpreter, and the runner held the compiler to the same output (a
`run(…)` directive is a claim about both machines). A `fail(…)` row
reads `run (wolf)` even where its page prints lupin's refusal too: the
console gate replays that transcript, but the head asks the compiler
alone, and the column is the head's. Chapter 26's `count` is the
mirror case: it prints compiled transcripts (the interpreter's missing
filesystem until lupin 0.1.36; since bs49 a choice the chapter makes),
so several of its stems are tagged `· wolf` while the distilled
solution program on disk is a `run(…)` file both machines execute.

Tier totals: 32 run (lupin) · 9 run (lupin REPL) · 43 run (wolf) · 181 run (wolf + lupin) · 83 prose · 6 pending. That is 354.
(The totals and the tables were recounted mechanically against the
masters at bs21 — the previous header said 276/231 while the tables
had drifted from the marker count, ch05's 5-9 and 5-10 among the
missing rows. It happened again, and this time a gate caught it rather
than a reader: at bs45 the header said 331, the totals line 327 and the
table held 334 rows, while the masters defined 341. Two different
sevens had been read as one. Chapter 33 shipped seven exercises in
`673183b` and no section was ever added here for them, which is the gap
between 334 and 341; separately the totals line was re-based at
`510aa70` onto a number already five short and took two more rows
afterwards, which is the gap between 327 and 334. The header tracked
the table until `0e17afa` and has been exactly three behind since
`510aa70` added three rows without moving it.)
Five of the 41 `run (wolf)` are the `wolf-run(…)` lane the bs09 bump
added — 18-3, 18-5, 18-11, 18-15 and 22-7, each holding a `comptime fn` that the
reference interpreter declines by design. Twenty-eight are `fail(…)`
files, the compiler's static verdict. The other eight have no `.lu`
and keep a written tier; 24-6 among them is a package walkthrough, so
its transcript is the verbs' own output, replayed against a fixture. Which
lane executed a sample is not bookkeeping, and calling it that is what
let chapter 1 teach a call the compiler does not carry: a `run(…)`
directive is a claim about both machines, and a sample only one machine
serves says which one (`principles/TWO-MACHINES.md`).
Taxonomy spread (tags, hybrids counted once per kind): fingers 61 ·
comprehension 158 · extension 82 · spelunking 29 · design 38.

Four stems are printed under a section other than the one this index
assigns them, each deliberately: 13-2 (printed in §13.2, where the race
it feeds lives), 18-6 (printed in §18.4), 18-15 (a chapter-batch stem printed at
§18.4's end), and 23-6 (printed in §23.1). Two more
was printed in another *chapter* until bs52 and is not now: chapter
4's 4-3 and 4-4 ended §7.4 and §7.5, because the call-site `mut` they
need is taught there. 4-3 is chapter 7's 7-6, and 4-4 is retired into
7-9, which asked the same question with its signatures given; neither
number is reused (EXERCISES.md §1). 24-8 is a chapter-batch stem printed inside §24.3,
ahead of 24-7; the batch is the chapter's last two either way.

## ch01 — 11 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §1.1 — exemplar batch (EXERCISES.md §5) | 1-1 | fingers · lupin | run (wolf + lupin) |
| §1.3 — exemplar batch (EXERCISES.md §5) | 1-2 | comprehension · lupin | run (wolf + lupin) |
| §1.1 — exemplar batch (EXERCISES.md §5) | 1-3 | fingers · lupin | run (wolf + lupin) |
| §1.4 — The REPL: a spec you can interrogate | 1-4 | fingers · lupin REPL | run (lupin REPL) |
| §1.3 — Scripts before projects | 1-5 | fingers + extension · lupin | run (wolf + lupin) |
| §1.5 — What `run` was doing for you | 1-6 | spelunking · lupin | run (wolf) |
| §1.5 — What `run` was doing for you | 1-8 | comprehension · wolf + lupin | run (wolf + lupin) |
| §1.2 — Two implementations, one language | 1-7 | fingers · wolf + lupin | run (wolf + lupin) |
| §1.3 — Scripts before projects | 1-9 | fingers · lupin | run (wolf + lupin) |
| §1.5 — What `run` was doing for you | 1-10 | comprehension · lupin | run (wolf + lupin) |
| §1.1 — A program worth keeping | 1-11 | fingers · lupin | run (wolf + lupin) |

## ch02 — 15 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §2.3 — exemplar batch (EXERCISES.md §5) | 2-1 | comprehension · lupin REPL | run (lupin REPL) |
| §2.1 — exemplar batch (EXERCISES.md §5) | 2-2 | fingers · lupin | run (wolf + lupin) |
| §2.3 — exemplar batch (EXERCISES.md §5) | 2-3 | comprehension · lupin | run (wolf + lupin) |
| §2.4 — exemplar batch (EXERCISES.md §5) | 2-4 | extension · lupin | run (wolf + lupin) |
| §2.2 — Multiline and raw | 2-5 | comprehension · lupin REPL | run (lupin REPL) |
| §2.3 — Bytes, honestly | 2-6 | comprehension · lupin REPL | run (lupin REPL) |
| §2.4 — Iterating meaning | 2-7 | extension · lupin | run (wolf + lupin) |
| §2.4 — Iterating meaning | 2-9 | comprehension · wolf | run (wolf + lupin) |
| §2.5 — What the machine does | 2-8 | comprehension · lupin REPL | run (lupin REPL) |
| §2.1 — Literals, methods, interpolation | 2-12 | comprehension + extension · lupin | run (wolf + lupin) |
| §2.2 — Multiline and raw | 2-13 | fingers · lupin | run (wolf + lupin) |
| §2.4 — Iterating meaning | 2-10 | fingers · lupin | run (wolf + lupin) |
| §2.4 — Iterating meaning | 2-11 | fingers · lupin | run (wolf + lupin) |
| §2.4 — Iterating meaning | 2-14 | fingers · lupin | run (wolf + lupin) |
| §2.4 — Iterating meaning (master only, not printed) | 2-15 | extension · lupin | run (wolf + lupin) |

## ch03 — 17 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §3.2, §3.4 — exemplar batch (EXERCISES.md §5) | 3-1 | comprehension · lupin | run (wolf + lupin) |
| §3.1 — exemplar batch (EXERCISES.md §5) | 3-2 | comprehension · wolf + lupin | run (wolf) |
| §3.3 — exemplar batch (EXERCISES.md §5) | 3-3 | comprehension · lupin | run (wolf + lupin) |
| §3.3 — exemplar batch (EXERCISES.md §5) | 3-4 | comprehension · lupin | run (wolf + lupin) |
| §3.2 — exemplar batch (EXERCISES.md §5) | 3-5 | design | prose |
| §3.3 — Arithmetic that traps | 3-6 | extension (break-it-on-purpose) · lupin | run (wolf + lupin) |
| §3.3 — Arithmetic that traps | 3-7 | comprehension · lupin | run (wolf + lupin) |
| §3.1 — `let`, `var`, and handing values over | 3-8 | comprehension · lupin | run (wolf + lupin) |
| §3.2 — Everything is an expression | 3-9 | fingers · lupin | run (wolf + lupin) |
| Chapter batch | 3-10 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 3-11 | fingers · lupin | run (wolf + lupin) |
| Chapter batch | 3-12 | fingers · lupin | run (wolf + lupin) |
| Chapter batch (master only, not printed) | 3-13 | comprehension · lupin | run (lupin) |
| Chapter batch | 3-14 | fingers · lupin | run (wolf + lupin) |
| §3.2 — Everything is an expression | 3-15 | fingers · lupin | run (wolf + lupin) |
| §3.5 — Enums | 3-16 | extension (break-it-on-purpose) · wolf | run (wolf + lupin) |
| §3.5 — Enums | 3-17 | comprehension · lupin | run (wolf + lupin) |

## ch04 — 9 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §4.2 — exemplar batch (EXERCISES.md §5) | 4-1 | fingers · lupin | run (wolf + lupin) |
| §4.3 — exemplar batch (EXERCISES.md §5) | 4-2 | comprehension · lupin | run (wolf + lupin) |
| §4.1 — Signatures are the contract | 4-5 | comprehension · lupin | run (wolf + lupin) |
| §4.3 — `defer` | 4-6 | comprehension · lupin | run (wolf + lupin) |
| Chapter batch | 4-7 | extension · lupin | run (wolf + lupin) |
| §4.1 — Signatures are the contract | 4-10 | fingers · lupin | run (wolf + lupin) |
| §4.2 — Functions as values | 4-9 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 4-8 | fingers · lupin | run (wolf + lupin) |
| Chapter batch | 4-11 | extension · lupin | run (wolf + lupin) |

## ch05 — 16 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §5.1 — exemplar batch (EXERCISES.md §5) | 5-1 | fingers · lupin | run (wolf + lupin) |
| §5.1 — exemplar batch (EXERCISES.md §5) | 5-2 | fingers · lupin | run (wolf + lupin) |
| §5.3 — exemplar batch (EXERCISES.md §5) | 5-3 | extension · lupin | run (wolf + lupin) |
| §5.4 — exemplar batch (EXERCISES.md §5) | 5-4 | comprehension · lupin | run (wolf + lupin) |
| §5.3 — exemplar batch (EXERCISES.md §5) | 5-5 | design | prose |
| §5.1 — `List`, `Map`, `Set`, tuples | 5-6 | extension · wolf + lupin | run (wolf + lupin) |
| §5.2 — The combinator style | 5-8 | comprehension · pending | pending |
| §5.5 — Structs | 5-16 | fingers · lupin | run (wolf + lupin) |
| §5.5 — Structs | 5-17 | extension · lupin | run (wolf + lupin) |
| §5.6 — Traits | 5-18 | design | prose |
| Chapter batch | 5-7 | fingers + extension · lupin | run (wolf + lupin) |
| §5.1 — `List`, `Map`, `Set`, tuples | 5-12 | fingers · lupin | run (wolf + lupin) |
| §5.1 — `List`, `Map`, `Set`, tuples | 5-14 | fingers · lupin | run (wolf + lupin) |
| Chapter batch | 5-11 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 5-13 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 5-15 | extension · lupin | run (wolf + lupin) |

## ch06 — 15 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §6.1 — exemplar batch (EXERCISES.md §5) | 6-1 | fingers · lupin | run (wolf + lupin) |
| §6.2 — exemplar batch (EXERCISES.md §5) | 6-2 | comprehension · lupin | run (wolf + lupin) |
| §6.1 — exemplar batch (EXERCISES.md §5) | 6-3 | extension · lupin | run (wolf + lupin) |
| §6.2 — exemplar batch (EXERCISES.md §5) | 6-4 | comprehension · lupin | run (wolf + lupin) |
| §6.3 — exemplar batch (EXERCISES.md §5) | 6-5 | comprehension · lupin | run (wolf + lupin) |
| §6.1 — `!T` and the row | 6-6 | comprehension · lupin | run (wolf + lupin) |
| §6.2 — `?`, `else`, `else |err|` | 6-14 | comprehension + extension · lupin | run (wolf + lupin) |
| §6.2 — `?`, `else`, `else |err|` | 6-7 | extension · lupin | run (wolf + lupin) |
| §6.4 — Hardening by refactor | 6-9 | extension · lupin | run (wolf + lupin) |
| §6.5 — Capstone: wordcount | 6-10 | extension · lupin | run (wolf + lupin) |
| §6.6 — `match` over the value | 6-15 | comprehension · wolf + lupin | run (wolf + lupin) |
| Chapter batch | 6-8 | design | prose |
| Chapter batch | 6-11 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 6-12 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 6-13 | extension · lupin | run (wolf + lupin) |

## ch07 — 23 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §7.1 — The error we owed you | 7-1 | comprehension · wolf + lupin | run (wolf + lupin) |
| §7.2 — Values are trees | 7-2 | fingers · lupin | run (wolf + lupin) |
| §7.2 — Values are trees | 7-3 | extension (break-it-on-purpose) · wolf + lupin | run (wolf) |
| §7.2 — Values are trees | 7-4 | comprehension · lupin | run (wolf + lupin) |
| §7.3 — Borrowing without the word | 7-5 | comprehension · lupin; static verdict · pending | pending |
| §7.4 — `mut` at both ends | 7-6 | extension · wolf + lupin | run (wolf + lupin) |
| §7.4 — `mut` at both ends | 7-7 | fingers + spelunking · lupin | run (wolf + lupin) |
| §7.5 — Field-granular exclusivity | 7-8 | comprehension · wolf + lupin | run (wolf) |
| §7.5 — Field-granular exclusivity | 7-9 | comprehension + spelunking · wolf + lupin | run (wolf + lupin) |
| §7.6 — Why there are no lifetimes | 7-10 | spelunking · wolf | run (wolf) |
| §7.6 — Why there are no lifetimes | 7-11 | design | prose |
| §7.7 — What the machine does | 7-12 | fingers · lupin REPL | run (lupin REPL) |
| §7.8 — Deciding at run time | 7-13 | extension · lupin | run (wolf + lupin) |
| §7.8 — Deciding at run time | 7-14 | design | prose |
| Chapter batch | 7-15 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 7-16 | comprehension + extension · lupin | run (wolf + lupin) |
| Chapter batch | 7-17 | fingers · lupin | run (wolf + lupin) |
| Chapter batch | 7-18 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 7-19 | fingers · lupin | run (wolf + lupin) |
| Chapter batch | 7-20 | extension · wolf + lupin | run (wolf + lupin) |
| Chapter batch | 7-21 | extension · wolf + lupin | run (wolf + lupin) |
| Chapter batch | 7-22 | extension · wolf + lupin | run (wolf + lupin) |
| Chapter batch | 7-23 | comprehension + spelunking · wolf + lupin | run (wolf + lupin) |

## ch08 — 19 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §8.1 — You already think in regions | 8-1 | comprehension · prose | prose |
| §8.2 — The block form | 8-2 | fingers · lupin | run (wolf + lupin) |
| §8.2 — The block form | 8-3 | comprehension · wolf | run (wolf) |
| §8.3 — Regions are values | 8-4 | fingers · lupin REPL | run (lupin REPL) |
| §8.3 — Regions are values | 8-5 | comprehension · lupin | run (lupin) |
| §8.4 — Cycles are fine here | 8-6 | fingers · wolf + lupin | run (wolf + lupin) |
| §8.4 — Cycles are fine here | 8-7 | extension · pending | pending |
| §8.5 — Freeze | 8-8 | comprehension · wolf + lupin | run (wolf) |
| §8.5 — Freeze | 8-9 | comprehension + spelunking · wolf | run (wolf) |
| §8.5 — Freeze | 8-10 | comprehension · lupin | run (lupin) |
| §8.6 — Open, and open again | 8-11 | comprehension · lupin | run (wolf + lupin) |
| §8.7 — `shared` and `handle` | 8-12 | comprehension · lupin | run (lupin) |
| §8.7 — `shared` and `handle` | 8-13 | design | prose |
| §8.8 — What the machine does | 8-14 | spelunking · wolf | run (wolf) |
| Chapter batch | 8-15 | extension · wolf + lupin | run (wolf + lupin) |
| Chapter batch | 8-16 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 8-17 | extension · lupin | run (wolf + lupin) |
| §8.9 — The ledger, and a budget on it | 8-18 | fingers · lupin | run (wolf + lupin) |
| §8.9 — The ledger, and a budget on it | 8-19 | extension · lupin | run (wolf + lupin) |

## ch09 — 15 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §9.1 — The three rings | 9-1 | fingers + spelunking | prose |
| §9.2 — Raw-tier rules | 9-2 | fingers · wolf + lupin | run (wolf + lupin) |
| §9.2 — Raw-tier rules | 9-3 | comprehension · lupin | run (lupin) |
| §9.2 — Raw-tier rules | 9-4 | comprehension · lupin | run (lupin) |
| §9.3 — The oracle you actually run | 9-5 | fingers + comprehension · lupin | run (lupin) |
| §9.3 — The oracle you actually run | 9-6 | comprehension · lupin | run (lupin) |
| §9.4 — The one door back | 9-7 | comprehension · lupin | run (lupin) |
| §9.5 — `#include`-grade C | 9-8 | fingers · wolf + lupin | run (wolf + lupin) |
| §9.6 — FFI and regions | 9-9 | comprehension · lupin | run (lupin) |
| §9.7 — Auditing: `#[trusted]` and the audit surface | 9-10 | spelunking · lupin | run (wolf + lupin) |
| §9.8 — The four-tier picture | 9-11 | comprehension · prose | prose |
| §9.8 — The four-tier picture | 9-12 | design | prose |
| Chapter batch | 9-13 | extension (break-it-on-purpose) · lupin | run (lupin) |
| Chapter batch | 9-14 | comprehension · lupin | run (lupin) |
| Chapter batch | 9-15 | fingers · lupin | run (lupin) |

## ch10 — 10 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §10.1 — The task tree | 10-1 | fingers · lupin | run (wolf + lupin) |
| §10.1 — The task tree | 10-2 | comprehension · lupin | run (wolf + lupin) |
| §10.1 — The task tree | 10-3 | comprehension · lupin | run (wolf + lupin) |
| §10.2 — The leaked goroutine, retired | 10-4 | extension (break-it-on-purpose) · lupin | run (lupin) |
| §10.2 — The leaked goroutine, retired | 10-5 | spelunking · lupin | run (lupin) |
| §10.3 — The dropped error, surfaced | 10-6 | comprehension · lupin | run (wolf + lupin) |
| §10.3 — The dropped error, surfaced | 10-7 | extension · lupin | run (wolf + lupin) |
| §10.4 — Cancellation | 10-8 | comprehension · lupin | run (wolf + lupin) |
| Chapter batch | 10-9 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 10-10 | design | prose |

## ch11 — 8 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §11.1 — The scope as a capability | 11-1 | fingers · wolf + lupin | run (wolf + lupin) |
| §11.1 — The scope as a capability | 11-2 | comprehension · lupin | run (lupin) |
| §11.1 — The scope as a capability | 11-3 | comprehension · lupin | run (lupin) |
| §11.2 — The background refresher | 11-4 | extension · lupin | run (wolf + lupin) |
| §11.2 — The background refresher | 11-5 | comprehension + schedule play · lupin | run (wolf + lupin) |
| §11.3 — The structured dump | 11-6 | spelunking · lupin REPL | run (lupin REPL) |
| §11.3 — The structured dump | 11-7 | comprehension · lupin REPL | run (lupin REPL) |
| Chapter batch | 11-8 | design | prose |

## ch12 — 11 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §12.1 — Typed channels | 12-1 | fingers · lupin | run (wolf + lupin) |
| §12.1 — Typed channels | 12-2 | extension (break-it-on-purpose) · lupin | run (lupin) |
| §12.2 — `select` with timeouts | 12-3 | comprehension · lupin | run (wolf + lupin) |
| §12.2 — `select` with timeouts | 12-4 | comprehension + schedule play · lupin | run (wolf + lupin) |
| §12.2 — `select` with timeouts | 12-5 | spelunking · lupin | run (lupin) |
| §12.3 — When channels are the wrong queue | 12-6 | extension · lupin | run (wolf + lupin) |
| §12.3 — When channels are the wrong queue | 12-7 | design | prose |
| §12.4 — `when (a, b)` | 12-8 | comprehension · lupin | run (wolf + lupin) |
| §12.4 — `when (a, b)` | 12-9 | extension (break-it-on-purpose) · wolf + lupin | run (wolf) |
| §12.3 — When channels are the wrong queue | 12-10 | extension · lupin | run (wolf + lupin) |
| §12.3 — When channels are the wrong queue | 12-11 | extension · wolf + lupin | run (wolf + lupin) |

## ch13 — 11 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §13.1 — `par` | 13-1 | comprehension · wolf + lupin | run (wolf + lupin) |
| §13.1 — `par` | 13-2 → printed in §13.2 | fingers · lupin | run (wolf + lupin) |
| §13.2 — The race that does not compile | 13-3 | comprehension · wolf + lupin | run (wolf) |
| §13.2 — The race that does not compile | 13-4 | spelunking · lupin | run (wolf + lupin) |
| Chapter batch | 13-5 | extension · lupin | run (wolf + lupin) |
| §13.1 — `par` | 13-6 | extension · wolf + lupin | run (wolf + lupin) |
| Chapter batch | 13-7 | comprehension · lupin | run (wolf + lupin) |
| §13.1 — `par` | 13-8 | design | prose |
| Chapter batch | 13-9 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 13-10 | comprehension + extension · lupin | run (wolf + lupin) |
| Chapter batch | 13-11 | extension · lupin | run (wolf + lupin) |

## ch14 — 10 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §14.1 — Armstrong's argument, one page | 14-1 | comprehension · lupin | run (wolf + lupin) |
| §14.1 — Armstrong's argument, one page | 14-2 | design | prose |
| §14.2 — Crash means bulk-free | 14-3 | comprehension · lupin | run (wolf + lupin) |
| §14.2 — Crash means bulk-free | 14-4 | comprehension · lupin | run (wolf + lupin) |
| §14.2 — Crash means bulk-free | 14-5 | comprehension · lupin | run (wolf + lupin) |
| §14.3 — Mailboxes | 14-6 | fingers · lupin | run (wolf + lupin) |
| §14.3 — Mailboxes | 14-7 | extension · lupin | run (wolf + lupin) |
| §14.3 — Mailboxes | 14-8 | design | prose |
| Chapter batch | 14-9 | comprehension + schedule play · lupin | run (wolf + lupin) |
| Chapter batch | 14-10 | extension · lupin | run (wolf + lupin) |

## ch15 — 9 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §15.1 — Two primitives | 15-1 | comprehension · lupin | run (wolf + lupin) |
| §15.1 — Two primitives | 15-2 | comprehension · lupin | run (wolf + lupin) |
| §15.1 — Two primitives | 15-3 | design | prose |
| §15.2 — A supervisor in forty lines | 15-4 | fingers · lupin | run (wolf + lupin) |
| §15.2 — A supervisor in forty lines | 15-5 | comprehension · lupin | run (wolf + lupin) |
| §15.2 — A supervisor in forty lines | 15-6 | extension · lupin | run (wolf + lupin) |
| §15.3 — The root supervisor | 15-7 | design | prose |
| §15.3 — The root supervisor | 15-8 | spelunking · corpus | prose |
| Chapter batch | 15-9 | design | prose |

## ch16 — 10 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §16.1 — `ch.send(move r)` | 16-1 | comprehension · lupin | run (wolf + lupin) |
| §16.1 — `ch.send(move r)` | 16-2 | fingers · lupin | run (wolf + lupin) |
| §16.1 — `ch.send(move r)` | 16-3 | extension (break-it-on-purpose) · lupin | run (lupin) |
| §16.2 — Freeze, then share | 16-4 | comprehension · lupin | run (wolf + lupin) |
| §16.2 — Freeze, then share | 16-5 | design | prose |
| §16.3 — The honest lineup | 16-6 | design | prose |
| Chapter batch | 16-7 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 16-8 | comprehension + schedule play · lupin | run (wolf + lupin) |
| Chapter batch | 16-9 | comprehension · wolf + lupin | run (wolf) |
| Chapter batch | 16-10 | extension · lupin | run (wolf + lupin) |

## ch17 — 9 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §17.1 — The bug that typechecks | 17-1 | comprehension · lupin | run (wolf + lupin) |
| §17.1 — The bug that typechecks | 17-2 | comprehension (schedule play) · lupin | run (lupin) |
| §17.2 — The seed, the schedule, and the frontier | 17-3 | fingers · lupin | run (wolf + lupin) |
| §17.2 — The seed, the schedule, and the frontier | 17-4 | comprehension · lupin | run (lupin) |
| §17.2 — The seed, the schedule, and the frontier | 17-5 | spelunking · lupin | run (lupin) |
| §17.3 (held, not printed) — `--chaos` | 17-6 | comprehension · pending | run (wolf + lupin) |
| §17.3 — Scope honesty (what exploration cannot see) | 17-7 | comprehension · lupin | run (lupin) |
| §17.3 — Scope honesty (what exploration cannot see) | 17-8 | design | prose |
| Chapter batch | 17-9 | extension (break-it-on-purpose) · lupin | run (lupin) |

## ch18 — 15 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §18.1 — Wolf at compile time | 18-1 | comprehension · wolf | run (wolf) |
| §18.1 — Wolf at compile time | 18-2 | comprehension · wolf | run (wolf) |
| §18.1 — Wolf at compile time (not printed; see the note at the head) | 18-3 | fingers · wolf | run (wolf) |
| §18.2 — Types as values | 18-4 | comprehension · wolf | run (wolf) |
| §18.2 — Types as values (not printed; see the note at the head) | 18-5 | extension · wolf | run (wolf) |
| §18.4 — What it refuses to do (printed there, not §18.3) | 18-6 | spelunking · wolf | run (wolf) |
| §18.4 — What it refuses to do | 18-7 | comprehension · wolf | run (wolf) |
| §18.4 — What it refuses to do | 18-8 | comprehension · wolf | run (wolf) |
| §18.4 — What it refuses to do | 18-9 | comprehension · wolf | run (wolf) |
| §18.4 — What it refuses to do | 18-10 | extension (break-it-on-purpose) · wolf | run (wolf) |
| Chapter batch (not printed; see the note at the head) | 18-11 | extension · wolf | run (wolf) |
| Chapter batch | 18-12 | design | prose |
| §18.3 — Where comptime already touched your code | 18-13 | spelunking · wolf | run (wolf) |
| §18.3 — Where comptime already touched your code | 18-14 | comprehension · wolf | run (wolf) |
| Chapter batch (printed in §18.4) | 18-15 | extension · wolf | run (wolf) |

## ch19 — 5 exercises

*(the bs18 set; the chapter is Reading the release tier since the
re-draw. 19-1's solution transcript also builds and runs the release
binary; the tier names the directive's executor.)*

| section | exercise | type · checker | tier |
|---|---|---|---|
| §19.1 — One program, two binaries | 19-1 | fingers · wolf + lupin | run (wolf + lupin) |
| §19.2 — The compiler hands LLVM less | 19-2 | comprehension · prose | prose |
| §19.3 — Reading a loss | 19-3 | comprehension · prose | prose |
| §19.3 — Reading a loss | 19-4 | comprehension · prose | prose |
| Chapter batch | 19-5 | design | prose |

## ch20 — 13 exercises

*(the bs18 printed four, then the contracts corpus — the old ch19
nine, renumbered +4 with their subject at the re-draw — unprinted
until the verifying compiler lands.)*

| section | exercise | type · checker | tier |
|---|---|---|---|
| §20.1 — The promises the language keeps | 20-1 | fingers · lupin | run (wolf + lupin) |
| §20.2 — The ledger and the clock | 20-2 | comprehension · prose | prose |
| §20.3 — The floors and the ratchets | 20-3 | comprehension · prose | prose |
| §20.4 — Exceptions, written and capped | 20-4 | design | prose |
| Contracts corpus (unprinted) | 20-5 | comprehension · pending | run (wolf) |
| Contracts corpus (unprinted) | 20-6 | comprehension · prose | prose |
| Contracts corpus (unprinted) | 20-7 | comprehension · prose | prose |
| Contracts corpus (unprinted) | 20-8 | fingers · wolf + lupin | run (wolf) |
| Contracts corpus (unprinted) | 20-9 | comprehension · prose | prose |
| Contracts corpus (unprinted) | 20-10 | spelunking · wolf | run (wolf) |
| Contracts corpus (unprinted) | 20-11 | comprehension · prose | prose |
| Contracts corpus (unprinted) | 20-12 | design | prose |
| Contracts corpus (unprinted) | 20-13 | extension · lupin | run (wolf + lupin) |

## ch21 — 9 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §21.1 — Aliasing | 21-1 | comprehension · prose | prose |
| §21.1 — Aliasing | 21-2 | fingers · lupin | run (wolf + lupin) |
| §21.2 — Arenas | 21-3 | comprehension · prose | prose |
| §21.3 — Layout | 21-4 | comprehension · prose | prose |
| §21.4 — Checked arithmetic's bill | 21-5 | comprehension · lupin | run (wolf + lupin) |
| §21.4 — Checked arithmetic's bill | 21-6 | spelunking · lupin | run (lupin) |
| §21.5 — Where C wins today | 21-7 | design | prose |
| Chapter batch | 21-8 | comprehension · pending | pending |
| Chapter batch | 21-9 | comprehension · prose | prose |

## ch22 — 14 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §22.1 — Directory = module | 22-1 | fingers · lupin | run (wolf + lupin) |
| §22.1 — Directory = module | 22-2 | comprehension · lupin | run (wolf) |
| §22.1 — Directory = module | 22-3 | comprehension · lupin | run (wolf) |
| §22.1 — Directory = module | 22-4 | comprehension · lupin | run (wolf) |
| §22.2 — No cycles | 22-5 | comprehension + extension · lupin | run (wolf + lupin) |
| §22.2 — No cycles | 22-6 | comprehension · prose | prose |
| §22.3 — No life before main | 22-7 | comprehension · wolf | run (wolf) |
| Chapter batch | 22-8 | design | prose |
| §22.1 — Directory = module | 22-11 | fingers · lupin | run (wolf + lupin) |
| §22.1 — Directory = module | 22-12 | comprehension + extension · lupin | run (wolf + lupin) |
| §22.2 — No cycles | 22-13 | spelunking · wolf | run (wolf) |
| Chapter batch | 22-9 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 22-10 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 22-14 | design | prose |

## ch23 — 8 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §23.1 — `wolf.pkg` is data | 23-1 | comprehension · prose | prose |
| §23.2 (held, not printed) — MVS in one page | 23-2 | comprehension · prose | prose |
| §23.2 (held, not printed) — MVS in one page | 23-3 | comprehension · prose | prose |
| §23.2 (held, not printed) — MVS in one page | 23-4 | comprehension · prose | prose |
| §23.3 — `wolf.sum` — the ledger | 23-5 | comprehension · prose | prose |
| §23.1 — `wolf.pkg` is data (printed there, not §23.3) | 23-6 | spelunking · wolf | run (wolf) |
| §23.4 (held, not printed) — Script mode, demystified | 23-7 | comprehension · pending | pending |
| Chapter batch | 23-8 | design | prose |

## ch24 — 8 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §24.1 — The threat, from history | 24-1 | spelunking · prose | prose |
| §24.1 — The threat, from history | 24-2 | comprehension · prose | prose |
| §24.1 — The threat, from history | 24-3 | comprehension · prose | prose |
| §24.2 — What replaces scripts | 24-4 | comprehension · wolf | run (wolf) |
| §24.2 — What replaces scripts | 24-5 | comprehension · wolf | run (wolf) |
| §24.3 — Capabilities and `wolf audit` | 24-6 | comprehension · wolf | run (wolf) |
| §24.4 — What the covenant costs | 24-7 | design | prose |
| Chapter batch | 24-8 | comprehension · prose | prose |

## ch25 — 8 exercises

*§25.3 shipped at bs20; none of these eight is printed — each leans on
a held subject (the masters' header has the accounting).*

| section | exercise | type · checker | tier |
|---|---|---|---|
| §25.1 — Editions per package | 25-1 | comprehension · prose | prose |
| §25.1 — Editions per package | 25-2 | comprehension · prose | prose |
| §25.2 — The stdlib posture | 25-3 | comprehension · prose | prose |
| §25.2 — The stdlib posture | 25-4 | comprehension · prose | prose |
| §25.2 — The stdlib posture | 25-5 | comprehension · prose | prose |
| §25.3 — Publishing | 25-6 | design | prose |
| §25.3 — Publishing | 25-7 | comprehension · prose | prose |
| Chapter batch | 25-8 | design | prose |

## ch26 — 6 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §26.3 — The same machine as a `match` | 26-1 | fingers · wolf | run (wolf + lupin) |
| §26.3 — The same machine as a `match` | 26-2 | comprehension · lupin | run (wolf + lupin) |
| §26.4 — Per file, and a total | 26-3 | extension · wolf | run (wolf + lupin) |
| §26.4 — Per file, and a total | 26-4 | comprehension · wolf | run (wolf) |
| §26.5 — Where wolf is not shorter | 26-5 | spelunking · wolf | prose |
| §26.5 — Where wolf is not shorter | 26-6 | design | prose |

## ch27 — 8 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| Chapter batch | 27-1 | fingers · lupin | run (wolf + lupin) |
| Chapter batch | 27-2 | comprehension · lupin | run (wolf + lupin) |
| Chapter batch | 27-3 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 27-4 | comprehension · lupin | run (wolf + lupin) |
| Chapter batch | 27-5 | spelunking · the C twin | prose |
| Chapter batch | 27-6 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 27-7 | design | prose |
| Chapter batch | 27-8 | design | prose |

## ch28 — 7 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| Chapter batch | 28-1 | fingers · lupin | run (wolf + lupin) |
| Chapter batch | 28-2 | comprehension · lupin | run (wolf + lupin) |
| Chapter batch | 28-3 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 28-4 | comprehension · lupin | run (wolf + lupin) |
| Chapter batch | 28-5 | spelunking · the C twin | prose |
| Chapter batch | 28-6 | extension · lupin | run (wolf + lupin) |
| Chapter batch | 28-7 | design | prose |

## ch30 — 7 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| Chapter batch | 30-1 | fingers · wolf | prose |
| Chapter batch | 30-2 | comprehension · wolf | prose |
| Chapter batch | 30-3 | comprehension · wolf | run (wolf + lupin) |
| Chapter batch | 30-4 | extension · wolf | run (wolf + lupin) |
| Chapter batch | 30-5 | extension · wolf | run (wolf + lupin) |
| Chapter batch | 30-6 | spelunking · wolf | prose |
| Chapter batch | 30-7 | design | prose |

Chapter 31 contributes no row: the solo publishes six milestone
checkpoints instead of exercises, and it is the solutions policy's one
exception (EXERCISES.md §4). Chapter 29 contributes none either — its
chapter is held.

30-1's and 30-2's tier is `prose` for two different reasons. 30-1 needs no
program of its own: the two it measures are `samples/projects/seqgrep/`
and `samples/projects/pargrep/`, both printed in the chapter and both
checked. 30-2's program is deliberately flaky — a buffered `hits` channel
loses hits, which is the exercise — and a sample whose output varies
between runs cannot be a CI sample, so the solution page carries the
twenty-run measurement instead. Both reasons are stated on the solution
pages rather than only here.

## ch33 — 7 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §33.1 — A door of your own | 33-1 | fingers · lupin | run (wolf + lupin) |
| §33.2 — Waiting on the whole set | 33-2 | comprehension · lupin | run (wolf + lupin) |
| §33.3 — The loop | 33-3 | extension · lupin | run (wolf + lupin) |
| §33.4 — Many hands on one door | 33-4 | comprehension · lupin | run (wolf + lupin) |
| Chapter batch | 33-5 | spelunking · prose | prose |
| Chapter batch | 33-6 | design | prose |
| Chapter batch | 33-7 | extension · lupin | run (wolf + lupin) |

Chapter 33 took the next free number rather than renumbering thirty
others (TOC.md §Deltas), and this section is late for the same reason it
was missed: it sorts after ch30 and before the appendix, where nothing
walking the chapters in order passes it. All seven stems are printed in
`book/ch33.md` and five carry programs; 33-5 and 33-6 are prose.

## ch34 — 7 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| §34.1 — A signal is an event | 34-1 | extension · wolf | run (wolf) |
| §34.2 — Sending, numbering, and what was ignored | 34-2 | comprehension · prose | prose |
| §34.3 — Who this process is, and its terminal | 34-3 | comprehension · prose | prose |
| §34.4 — What a call charges, and where it is refused | 34-4 | comprehension · prose | prose |
| Chapter batch | 34-5 | spelunking · prose | prose |
| Chapter batch | 34-6 | design | prose |
| Chapter batch | 34-7 | extension · wolf | run (wolf) |

Chapter 34 took the next free number after chapter 33, by the same rule
(TOC.md §Deltas, bs67). All seven stems are printed in `book/ch34.md`;
34-1 and 34-7 carry programs, and both are `wolf-run(…)`: they import
`std.signal`, which the interpreter unpacked from its own archive does
not have.

## appx — 14 exercises

| section | exercise | type · checker | tier |
|---|---|---|---|
| Appendix B — the trap zoo | B-1 | comprehension · lupin | run (wolf + lupin) |
| Appendix B — the trap zoo | B-2 | comprehension · lupin | run (wolf + lupin) |
| Appendix B — the trap zoo | B-3 | comprehension · lupin | run (wolf + lupin) |
| Appendix B — the trap zoo | B-4 | comprehension · lupin | run (lupin) |
| Appendix B — the trap zoo | B-5 | comprehension · lupin | run (lupin) |
| Appendix B — the trap zoo | B-6 | comprehension · lupin | run (lupin) |
| Appendix B — the trap zoo | B-7 | comprehension · lupin | run (lupin) |
| Appendix B — the trap zoo | B-8 | comprehension · lupin | run (wolf + lupin) |
| Appendix B — the trap zoo | B-9 | comprehension · lupin | run (lupin) |
| Appendix B — the trap zoo | B-10 | comprehension · pending | pending |
| Appendix B — the trap zoo | B-11 | comprehension · lupin | run (lupin) |
| Appendix C — the diagnostic catalog | C-1 | spelunking · wolf | run (wolf) |
| Appendix C — the diagnostic catalog | C-2 | comprehension · wolf + lupin | run (wolf) |
| Appendix C — the diagnostic catalog | C-3 | comprehension · prose | prose |
