# TOC.md — the table of contents

The full structure of *The Wolf Book*, owned here. It is derived from the
chapter plans in the bs01–bs11 sprint files, but where a sprint file and
this document disagree, this document wins and the delta is recorded in
§Deltas for that sprint's future author. Each section carries a one-line
promise: what the reader can *do* after it that they could not before.

Numbering: parts are numbered 1–5; chapters run 1–34, continuously
except for chapters 33 and 34, which arrived after the other thirty-two
were numbered and took the next free numbers rather than moving any of
them (§Deltas, bs30, bs67); sections are `N.M` and their numbers are the stable
anchors of the web edition (see DESIGN.md §Navigation).

---

## Front matter

- **How to read this book** — pick the on-ramp for your background
  (Python, Go, Rust, C), and learn the one promise: every sample in this
  book was executed by CI against the toolchain version printed in the
  colophon.
- **Notation** — read the code-block dialects (program, part, REPL
  transcript, console run, diagnostic) and the exercise numbering.

## Part 1 — Foundations

*The reader goes from nothing installed to writing real single-threaded
wolf, without hearing the word "lifetime."*

### Chapter 1 — Hello, Wolf
- 1.1 A program worth keeping — run a complete 15-line script that does
  something you would keep, before any installation ceremony.
- 1.2 Two implementations, one language — `wolf build` produces a
  binary, `wolf run` produces one and runs it, `lupin` interprets the
  same source; install both and watch them agree.
- 1.3 Scripts before projects — run `.lu` files directly with
  `wolf run`: no project, no venv, no lockfile to drift.
- 1.4 The REPL: a spec you can interrogate — start the interpreter's
  session, try expressions, and learn `:mem` exists before you need it.
- 1.5 What `run` was doing for you — meet `wolf build` and the shape of
  a compiled artifact.
- Exercises 1-1 … 1-3.

### Chapter 2 — Strings, honestly
- 2.1 Literals, methods, interpolation — write `"{x}"` in any literal
  and format anything with `"{total:>8.2}"`.
- 2.2 Multiline and raw — use `"""` dedented blocks and `r"…"` without
  escape archaeology.
- 2.3 Bytes, honestly — predict `"é".len`, slice by byte offset with
  checked ranges, and say why there is no `s[i]`.
- 2.4 Iterating meaning — walk `words()`, `lines()`, and `chars()` —
  pick the iterator that spells its unit, and meet `char`, the scalar
  the character tier is honest about.
- 2.5 What the machine does — know what a slice costs (two words) and
  what an f-string compiles to.
- Exercises 2-1 … 2-4.

### Chapter 3 — Values and expressions
- 3.1 `let`, `var`, and handing values over — declare, rebind, and read
  "assignment hands the value over" without the deep story (deferred,
  explicitly, to chapter 7).
- 3.2 Everything is an expression — get values out of `if`, `match`, and
  blocks; live without a ternary; write a one-expression `if` bare, `if
  c then a else b`.
- 3.3 Arithmetic that traps — predict overflow (a shift's included) and
  division by zero in every build profile, and spell intentional
  wrapping.
- 3.4 `match`, exhaustively — write a match the compiler proves total.
- 3.5 Enums — declare a closed set of values, give a variant a payload
  and the type a method, match it with no `_`, and let the compiler name
  every `match` a new variant needs.
- Exercises 3-1 … 3-5.

### Chapter 4 — Functions
- 4.1 Signatures are the contract — write signatures on items, nothing
  in bodies, and read a definition as its own documentation.
- 4.2 Functions as values — pass closures with `fn(a, b) expr`, compose
  them, return them.
- 4.3 `defer` — put cleanup next to acquisition and predict LIFO order.
- 4.4 Borrow by default — pass parameters with no sigils, return by
  move, and state the rule in one sentence.
- Exercises 4-1 … 4-11; 4-3 and 4-4 moved to chapter 7 (7-6, and into 7-9).

### Chapter 5 — Collections and generics without fear
- 5.1 `List`, `Map`, `Set`, tuples — build and index the workhorses.
- 5.2 The combinator style — chain `.pairs().sorted_by(…).take(n)` and
  then see what it desugars to.
- 5.3 Generics in square brackets — write `fn top[T](…)`, get errors at
  the definition site, read a generic enum, and never type a turbofish.
- 5.4 Indexing that traps — predict `xs[10]` on a one-element list.
- 5.5 Structs — give the receipt's row names: the declaration, the
  literal, a field read, a field write through `var`, and when a tuple
  is the better shape.
- 5.6 Traits — fix §5.3's refused `total[T]` with a bound, put a `Line`
  on a `Row` and a `Header` with one default body, read `==` on a
  struct or an enum as the `Eq` impl it dispatches to, write `best[T: Ord]` with
  no comparison function, `-` through `Neg`, a two-trait bound in one
  body, and leave knowing every operator a bound grants and the three
  it cannot.
- Exercises 5-1 … 5-5.

### Chapter 6 — Errors are values
- 6.1 `!T` and the row — read `int ! {Empty, NotDigit(Bad)}` as the
  complete list of what can go wrong.
- 6.2 `?`, `else`, `else |err|` — propagate with one character, default
  with one keyword, handle with a match on the row.
- 6.3 `errdefer` — run cleanup only on the error path, and predict both
  paths.
- 6.4 Hardening by refactor — take chapter 1's panicky script to
  production honesty one construct at a time.
- 6.5 Capstone: wordcount — build Part 1's whole toolkit into one real
  program, with a boxed promise: in Part 3 this loop parallelizes by
  changing one call.
- 6.6 `match` over the value — match on the call itself, row arms
  beside value arms, and the compiler naming the tag you forgot. The
  number is permanent and the section sits after 6.2, where the reader
  needs it (how-to-read's rule; added by bs57 for ruling #21).
- Exercises 6-1 … 6-5.

## Part 2 — Memory

*The reader holds wolf's entire memory model as one question — "who owns
this, and how big is the granule?" — asked at four sizes.*

### Chapter 7 — Who owns this?
- 7.1 The error we owed you — re-read chapter 3's use-after-move with
  its full explanation.
- 7.2 Values are trees — draw an ownership tree, move a subtree with
  `take`, copy only on purpose.
- 7.3 Borrowing without the word — state the parameter rule in one
  sentence and see why it needs no syntax.
- 7.4 `mut` at both ends — write `grow(mut list)` and grep a codebase
  for its entire mutation surface.
- 7.5 Field-granular exclusivity — pass `mut p.x, mut p.y` legally, and
  read the diagnostic when paths overlap.
- 7.6 Why there are no lifetimes — judge the trade with both sides
  shown, including the zero-copy parser wolf loses and what it does
  instead.
- 7.7 What the machine does — connect `mut`/`read`/moves to `noalias`,
  freezing, and memcpy-and-forget.
- 7.8 Deciding at run time — cast a binding to `dyn Draw`, count the
  two loads, and read why a temporary has no home.
- Exercises 7-1 ….

### Chapter 8 — Regions: memory in the shape you meant
- 8.1 You already think in regions — name the three arenas in programs
  you have already written.
- 8.2 The block form — open `region scratch { }`, allocate ambiently,
  walk away.
- 8.3 Regions are values — create, pass, and open regions as ordinary
  values.
- 8.4 Cycles are fine here — build the doubly-linked LRU Rust folklore
  says you cannot, and say what is checked at the border instead.
- 8.5 Freeze — publish an immutable snapshot with one verb and no copy.
- 8.6 Open, and open again — hold two regions open, checked disjoint.
- 8.7 `shared` and `handle` — choose an escape type by its failure
  contract, from the half-page decision table.
- 8.8 What the machine does — see bump allocation, wholesale free, and
  the aliasing fact C cannot state.
- 8.9 The ledger, and a budget on it — read what a region holds, cap
  what it may hold, and watch one over-budget request die without
  taking the process with it.
- Exercises 8-1 ….

### Chapter 9 — The escape hatch is a door, not a cliff
- 9.1 The three rings — grep a codebase for its complete unsafe surface.
- 9.2 Raw-tier rules — use C's pointer rules inside `unsafe`, with an
  oracle instead of an aliasing exam.
- 9.3 The oracle you actually run — inject a use-after-free and watch
  the checker fault it deterministically.
- 9.4 The one door back — re-enter safe code at the single sanctioned
  crossing.
- 9.5 `#include`-grade C — import a real header, call it, and wrap it in
  twenty safe lines.
- 9.6 FFI and regions — know what C may hold and for how long.
- 9.7 Auditing: `#[trusted]` and the audit surface — read a package's
  unsafe rings and hold its trusted roster to the manifest.
- 9.8 The four-tier picture — close Part 2 with the whole model on one
  page.
- Exercises 9-1 ….

## Part 3 — Concurrency

*The reader writes concurrent programs where leaks are structural
impossibilities, races do not compile, and a failing schedule is a seed
you can replay.*

### Chapter 10 — Spawning is a scope
- 10.1 The task tree — one arrow in, one arrow out; scope exit joins all
  children.
- 10.2 The leaked goroutine, retired — port Go's own leak example and
  watch the wolf version die honestly.
- 10.3 The dropped error, surfaced — see a child's error arrive at the
  scope join, handled or propagated.
- 10.4 Cancellation — reason about cooperative cancellation points,
  including the FFI boundary.
- Exercises 10-1 ….

### Chapter 11 — Scopes as values
- 11.1 The scope as a capability — spawn into a caller's scope, visibly.
- 11.2 The background refresher — build the connection-pool pattern
  without a detached anything.
- 11.3 The structured dump — read the task tree the interpreter shows.
- Exercises 11-1 ….

### Chapter 12 — Channels and select
- 12.1 Typed channels — synchronize with send/recv and one paragraph of
  happens-before.
- 12.2 `select` with timeouts — multiplex completion-based I/O without
  a task per idle connection.
- 12.3 When channels are the wrong queue — cite the numbers, reach for
  `std` queues.
- 12.4 `when (a, b)` — acquire lock sets whole, without ordering
  folklore.
- Exercises 12-1 ….

### Chapter 13 — Dividing one job
- 13.1 `par` — parallelize Part 1's wordcount by changing one call
  (the promise, kept, and the half of it that was overstated). Written
  at bs50, wolf 0.2.15.
- 13.2 The race that does not compile — introduce a real race and read
  the rejection with its three suggested fixes.
- Exercises 13-1 ….

### Chapter 14 — Procs: the unit of failure
- 14.1 Armstrong's argument, one page — align service, failure, and
  ownership on one boundary.
- 14.2 Crash means bulk-free — see a proc's death free its regions.
- 14.3 Mailboxes — build on typed channels; know why selective receive
  is absent.
- Exercises 14-1 ….

### Chapter 15 — Link, monitor, supervision
- 15.1 Two primitives — wire `link` for shared fate, `monitor` for exit
  reasons.
- 15.2 A supervisor in forty lines — build the one the language does not
  ship.
- 15.3 The root supervisor — give the daemon shape a name and a tree.
- Exercises 15-1 ….

### Chapter 16 — Region transfer: fearless messaging
- 16.1 `ch.send(move r)` — move a cyclic object graph across procs with
  one word and zero copies.
- 16.2 Freeze, then share — pick transfer or sharing by shape.
- 16.3 The honest lineup — run the same workload against Rust's
  `Arc<Mutex>`, and weigh it against what Erlang's copy and Go's share
  permit.
- Exercises 16-1 ….

### Chapter 17 — The failing schedule, replayed
- 17.1 The bug that typechecks — meet an ordering bug that survives the
  type system, and hear the book say so plainly.
- 17.2 The seed, the schedule, and the frontier — hunt the heisenbug
  with `--seed`, `--explore` and `--schedule`, pin its counterexample,
  reproduce it deterministically, and watch the fix close the frontier.
- 17.3 Scope honesty — know what exploration cannot see and what v1
  does not promise.
- Exercises 17-1 ….

## Part 4 — Systems

*The reader makes wolf fast and keeps it fast: comptime as the mechanism,
contracts as the promise, benchmarks as the referee — and ships code into
an ecosystem with no build scripts to fear.*

### Chapter 18 — Comptime: one tier, no macros
- 18.1 Wolf at compile time — evaluate ordinary wolf during
  compilation, and know from the compiler's own refusals that it
  happened there.
- 18.2 Types as values — pass a type as an argument, reflect its fields
  and its traits, and make the answer a build-stopping witness.
- 18.3 Where comptime already touched your code — recognize f-string
  compilation and const-generic normalization as the same mechanism.
- 18.4 What it refuses to do — trace each refusal to caching,
  auditability, or the audit surface of a dependency.
- Exercises 18-1 ….

### Chapter 19 — Reading the release tier
*written at bs18 (the ToC re-draw: the old ch19 subject, perf
contracts, is chapter 20's; the old ch20 subject waits for its
instrument — see the bs18 delta)*
- 19.1 One program, two binaries — `--release` changes how the binary
  is made and nothing it means: same answer, same traps, both tiers.
- 19.2 The compiler hands LLVM less — the emitted-IR ratio, what it
  measures, and what it deliberately does not (versioning buys time
  with instructions).
- 19.3 Reading a loss — disassembly-grounded diagnosis, the four
  kinds of slow, two worked losses from the suite's own ledger.
- Exercises 19-1 … 19-5.

### Chapter 20 — Perf contracts
*written at bs18; the verified-contracts surface has no checker, so
the chapter teaches the promises that are real (the language's own)
and the discipline that holds them — scope stated in §20.1*
- 20.1 The promises the language keeps — checked arithmetic in every
  profile, proof-gated check elimination, `wrapping[T]` as the
  renegotiation written in the signature; the v1 scope statement.
- 20.2 The ledger and the clock — dated verdict lines, the tick rule,
  three consecutive nightly holds and a human declaration.
- 20.3 The floors and the ratchets — deterministic gates: floors
  under what must not fall, ratchets over what must not grow back.
- 20.4 Exceptions, written and capped — the five-field entry form,
  the (d)-only class rule, the cap of three.
- Exercises 20-1 … 20-4 (the contracts corpus, 20-5 … 20-13, is
  written and unprinted until the checker lands).

### Chapter 21 — Beating C honestly
*three sections of five shipped (rp02, the declaration pass); the held
pair's reasons are in `book/ch21.md`'s HOLD note*
- 21.1 Aliasing — compare safe wolf against hand-`restrict` C on the
  same kernel.
- 21.2 Arenas — measure region allocation against malloc discipline.
- (held) 21.3 Layout — win a traversal benchmark with `Soa[T]` legally.
- 21.4 Checked arithmetic's bill — see the real post-optimization cost,
  from CI, dated.
- (held) 21.5 Where C wins today — read the current losses with tracking
  issues, regenerated each release.
- Exercises 21-1 ….

### Chapter 22 — Modules: the shape of a wolf project
*shipped (bs09)*
- 22.1 Directory = module — structure a project where files are
  invisible to importers.
- 22.2 No cycles — hit the error, do the interface-extraction refactor,
  and name what the rule buys, down to the export hash that proves it.
- 22.3 No life before main — replace `init()` registration with a
  comptime registry the compiler folds and a witness it settles.
- Exercises 22-1 … 22-8.

### Chapter 23 — Packages and dependencies
*two sections of four shipped (bs09); the held pair's reasons are in
`book/ch23.md`'s HOLD note*
- 23.1 `wolf.pkg` is data — read a manifest as the whole truth, and add
  a dependency without running anything.
- (held) 23.2 MVS in one page — get the same versions forever from the
  same manifest. Held at bs09: version arithmetic happens over registry
  dependencies, and resolving one is refused. The `(held)` prefix is
  what stops `verify-docs` demanding the heading in a shipped chapter;
  drop it when the section is written. The number stays reserved.
- 23.3 `wolf.sum` — the ledger — read the witness a build compares
  against, and know what it does and does not protect.
- (held) 23.4 Script mode, demystified — see chapter 1's frontmatter
  deps as the same machinery. Held at bs09: a script's frontmatter
  dependencies have no spelling.
- Exercises 23-1, 23-5, 23-6, 23-8 (23-2 … 23-4 written and unprinted
  with §23.2; 23-7 pending with §23.4).

### Chapter 24 — The covenant: no build scripts
*shipped (bs09) · Part 4's one Cage placement is at this chapter's head*
- 24.1 The threat, from history — event-stream, left-pad, build.rs; one
  paragraph each, sourced.
- 24.2 What replaces scripts — a manifest that cannot compute, plus the
  sandboxed comptime you already trust.
- 24.3 Capabilities and `wolf audit` — catch the dependency that
  suddenly wants `net`, and fail the build on it.
- 24.4 What the covenant costs — name the autotools-shaped things v1
  cannot vendor, and why the line holds.
- Exercises 24-1 … 24-8.

### Chapter 25 — Editions, stability, publishing
*one section of three shipped (bs20, by the human's 2026-08-31 ruling);
the held pair's gate — an edition mechanism and a std on the page — is
measured in `book/ch25.md`'s HOLD note*
- (held) 25.1 Editions per package — upgrade on your clock; no wolf 2.0, ever.
- (held) 25.2 The stdlib posture — depend on core, penumbra, or `std.x` with
  eyes open.
- 25.3 Publishing — ship `owner/pkg` with capabilities declared and
  semver with teeth.
- Exercises 25-1 … (all eight written and unprinted; the batch note in
  the masters says which held subjects they lean on).

### Chapter 33 — The serving loop
*shipped (bs30) · the part's late arrival, numbered at the end rather
than inserted — see §Deltas, bs30 · the book's first transport*
- 33.1 A door of your own — bind a loopback listener, take one
  connection, and read a network failure as a row you can name.
- 33.2 Waiting on the whole set — ask which of many sockets can be read
  without blocking, and learn that an empty answer is an answer.
- 33.3 The loop — serve several connections from one process with no
  task, no channel, and no scheduler.
- 33.4 Many hands on one door — size the hands with `os_cpus`, hand a
  listener to a child, and read what a lost accept race costs.
- Exercises 33-1 … 33-7.

### Chapter 34 — Signals and the process
*shipped (bs67) · numbered at the end of Part 4 by chapter 33's rule —
see §Deltas, bs67 · the book's first `use std.…` programs*
- 34.1 A signal is an event — listen, raise and wait by name, read the
  twenty-eight meanings, and see a set the shape rule refuses whole.
- 34.2 Sending, numbering, and what was ignored — probe a process with
  a send of nothing, reach a host's number only where a number is the
  interface, and read what a process was started ignoring.
- 34.3 Who this process is, and its terminal — read the ids it runs as
  and its parent, build a terminal mode that says what it wants of all
  five switches, and hand the runtime the restore at exit.
- 34.4 What a call charges, and where it is refused — name the
  capability each call needs, and what the interpreter and Windows
  decline.
- 34.5 Groups, and what the children did — ask a process group with a
  send of nothing, lead a group of your own, and poll the children for
  an end or a stop without blocking.
- 34.6 One signal at a time, and an end by one — ignore a fault meaning
  and live through the one a program sends itself, end a process by a
  signal its parent can read, and ask whether a child left a core.
- 34.7 A child that keeps running — fork a child that runs on from the
  call, read the parent's `(pid, h)` and the child's `(0, -1)`, and meet
  the `busy` rule while a task is live.
- 34.8 What an editor asks of the host — wait on descriptors, signals and
  a deadline at once, time it in nanoseconds, save a file so that a crash
  leaves the old one or the new one, and resolve a path to its canonical
  name.
- Exercises 34-1 … 34-7.

## Part 5 — Projects

*The reader builds five programs guided, one alone, and reads the
allocator they never needed — spending every skill the book taught and
learning nothing new, which is the point.*

The part's opening page states the **side-by-side honesty rule**: three
of these builds stand beside the C programs they descend from, wolf
wins are shown, and wolf non-wins are admitted in the text. Line counts
come from `wc`, not from vibes.

Gate notes below are CI vocabulary and stay out of reader text (TONE.md
§Tense discipline). A chapter waits for its gate *whole*: no project
ships partially. Chapters 26–28 shipped at the bs10 pin bump and the coda
(32) shipped at bs10's second pass; 29, 30 and 31 wait, and their notes
say on what.

### Chapter 26 — `count`, twice
*after K&R §1.5–1.6 · shipped (bs10) · Part 5's opener lands at this chapter's head*
- 26.1 The tool, twice — read the two-column form, and the honesty rule
  it runs on.
- 26.2 Ritchie's state machine — read the C twin whole, and name the two
  conventions it is built from.
- 26.3 The same machine as a `match` — write the wolf loop and say which
  column is shorter, from `wc`.
- 26.4 Per file, and a total — grow the program to many inputs, reading
  each through `fs_read_text` over rows.
- 26.5 Where wolf is not shorter — read the places the C wins, with the
  measurement.
- Exercises 26-1 ….

### Chapter 27 — `rpn`, twice
*after K&R §4.3 · shipped (bs10) · the part's one both-implementations project*
- 27.1 A stack and a switch — read the C twin, and find the value that
  means both "zero" and "empty".
- 27.2 The operand stack as a `List` — build the stack, push, pop.
- 27.3 Parse errors as payload-carrying tags — replace the error flag
  with a row, and propagate it with `?`.
- 27.4 The operator dispatch as a `match` — complete the calculator.
- 27.5 Develop interpreted, ship compiled — run the same source under
  lupin while writing it and `wolf build` it when done.
- Exercises 27-1 ….

### Chapter 28 — `wordtree`, twice
*after K&R §6.5 · shipped (bs10) · interpreted, for the reason in §Deltas*
- 28.1 The malloc showpiece — read the C twin, and count its allocations
  and its frees.
- 28.2 The tree in a region — allocate nodes ambiently and link them
  freely.
- 28.3 Counting words — grow the tree from real input.
- 28.4 The alphabetized walk — print both programs' output side by side
  and diff them.
- 28.5 The closing brace — replace `treefree` with a brace, and read the
  line counts for both programs.
- Exercises 28-1 ….

### Chapter 29 — `tinyvm`
*wolf-native · held · gate: `Pool`/`handle` executable on some lane —
closed on both, re-measured at the rp02 pin (§Deltas, rp02)*
- (held) 29.1 Fetch, decode, execute — build the dispatch loop as one `match`.
- (held) 29.2 Registers as a fixed `List` — give the machine its state.
- (held) 29.3 The heap as a `Pool` — allocate VM objects behind generational
  handles.
- (held) 29.4 A dangling reference is a stale handle — inject one and read the
  trap, not the exploit.
- Exercises 29-1 ….

### Chapter 30 — `pargrep`
*wolf-native · shipped (rp02) · compiled, for the reason in §Deltas · the
part's fourth project and its only concurrent one*
- 30.1 Sharding the input — split the work before spawning anything.
- 30.2 A task per shard — search slices inside one scope.
- 30.3 Results through a channel — collect matches without a lock.
- 30.4 The frozen pattern table — share one table across every task with
  no copy.
- 30.5 Testing with a seed — pin the one decision the machine makes for
  you, and make the answer not depend on the rest (X12; reworded at rp02,
  §Deltas).
- Exercises 30-1 … 30-7.

### Chapter 31 — `logden`, alone
*the solo · shipped (rp02) · carries the part's single Cage placement*
- 31.1 The problem — read the whole specification of the program, and
  nothing else.
- 31.2 The milestone ladder — check your own work against six tagged
  checkpoints, each publishing an input and an expected output, each with
  one hint.
- No walkthrough, and no solutions: checkpoints are published, answers
  are not (EXERCISES.md §Solutions policy — the one exception, and this
  chapter is now all of it).

### Chapter 32 — Coda: the allocator you never needed
*after K&R §8.7 · shipped (bs10 pass two) · interpreted, for the reason in
§Deltas · carries the part's second and final dark-Romantic placement*
- 32.1 Why C ends here — read why allocation is where K&R had to finish,
  and what this version leaves out.
- 32.2 A free-list allocator in a page — build one in the unsafe tier,
  because the floor is simpler-ruled than the safe tier.
- 32.3 The brace you already had — measure it twice, in lines and in
  audit surface, against chapter 28, where the whole job was one brace.

## Back matter

- **Appendix A — Grammar summary** — the surface grammar in one place,
  generated from the spec's `grammar.ebnf`, never hand-maintained.
- **Appendix B — Traps** — the twelve trap kinds, closed by
  `[conf.trap.set]`, each with kind, fault, and clause.
- **Appendix C — Diagnostics** — every stable error code the book shows,
  cross-checked against the compiler's catalog in CI.
- **Appendix D — Spec cross-reference** — book section → spec clause,
  for readers who want the normative text.
- **Appendix E — The driver's surface** — the whole of `wolf --help`,
  replayed rather than transcribed, and a page each for the three
  subcommands no chapter teaches: `fmt`, `init`, `vendor`.
- **Solutions** — every exercise in chapters 1–30 and 33, collapsed by default
  in the web edition, extracted and CI-run like all samples. The solo
  (chapter 31) publishes milestone checkpoints instead — the one
  exception, and the only one.
- **Glossary** — one term per concept, the copyedit enforcement list.
- **Index** — hand-curated entries plus every error code, trap kind,
  and flag; section numbers, not page numbers, in the web edition.
- **Errata** — the report address, the three kinds of correction, and
  what the web edition and a printed copy each promise.
- **Colophon** — the toolchain version this printing is true for, the
  CI-verified-samples guarantee, and the errata address.

---

## Deltas (per-sprint, for future authors)

Recorded where this ToC deliberately departs from the sprint files. The
sprint files remain the implementation contracts for everything else.

- **bs01:** the REPL moves from chapter 2 into chapter 1 (§1.4). The
  reader gets the lab bench before the strings chapter uses it; chapter
  2 then opens already holding the tool. bs01's "REPL as the chapter's
  lab bench" framing transfers to §1.4 intact.
- **bs01:** `wolf build` is a one-section chapter closer (§1.5), not a
  chapter-end aside; §1.2 is where installation happens.
- **rp-M1:** the "the book never asks for a second tool" promise is
  retired, not moved. It was never demonstrable — the book runs most of
  its programs under the reference interpreter and says so — and
  bs01's own amendment says a one-binary story is demonstrated or not
  told. §1.2 demonstrates the part that is true (`wolf` alone builds,
  runs, and ships a program) under its new title, "Two implementations,
  one language", which is also the front matter's framing.
- **bs02:** the hardening-by-refactor arc (sprint: chapter 6's teaching
  spine) is a named section (§6.4) distinct from the wordcount capstone
  (§6.5), so the capstone stays a build, not a rescue.
- **bs03:** the sprint's single chapter 7 keeps all its sections; the
  running-example seed (`shelf` value types) lives inside §7.2 and §7.6
  rather than as its own section — two forward-gestures to chapter 8 are
  the counted maximum.
- **bs06:** the sprint's four chapters map to chapters 10–13 unchanged;
  the `when (a, b)` material stays in the channels chapter (§12.4)
  rather than the parallel-iterators chapter its subject might suggest,
  because deadlock-freedom is a synchronization story.
- **bs07:** the sprint's four chapters map to 14–17 unchanged. §17.1's
  obligation — saying plainly that the heisenbug is an *ordering* bug,
  not a data race — is promoted to the section promise, since that
  honesty is the pitch's credibility.
- **bs07 (ch17's sections, 2026-08-11):** chapter 17 ships **three**
  sections, not four. The chaos section has no surface: `lupin run FILE
  --chaos` is `error: unexpected argument '--chaos' found`, and nothing
  in either implementation injects faults at effect points, so a
  section whose whole subject is injection cannot be written. The
  numbering closes up — the old 17.4 (scope honesty) is 17.3 — because
  chapter 17 had never shipped and its anchors were never published,
  which is the licence bs10 took when it restructured Part 5. Exercise
  17-6 (the chaos stem) is written, its baseline program runs green in
  the corpus, and it is **not printed** in the chapter; the day
  injection lands, the section and the exercise arrive together and the
  numbering grows a 17.4 at the end rather than renumbering anything.
  §17.2's title also changes: the contract, X12 and D23 name the flags
  `--schedules`/`--replay`/`--chaos`, and what ships is
  `--seed`/`--schedule`/`--explore`, so the section is titled for the
  instrument rather than for a spelling. The flag-branding feedback the
  contract asks be delivered before the naming decision closes is in
  `book/ch17.md`'s ledger, row 2.
- **bs07 (§15.2, recorded not edited):** the TOC promise reads "build
  one before being handed the stdlib's." There is no stdlib supervisor
  at the pin, so the section builds the supervisor, names the four
  decisions every supervisor makes, and gives the restart strategies as
  a design table — claiming no library. The promise wants rewording to
  "build the one the language does not ship"; left for bs11. **Reworded
  at rp01** to exactly that, since the row proposed the wording and the
  section has not moved.
- **bs07 (§16.3, recorded not edited):** the TOC promise reads "run the
  same program against Erlang's copy, Go's share, and Rust's
  `Arc<Mutex>`." The Rust half runs — vendored, compiled with warnings
  denied, asserted, and printed verbatim by the contrast rig. The
  Erlang and Go halves are credited prose boxes, for the reason
  chapter 10's Go boxes are: there is no Erlang or Go toolchain in the
  contrast lane, and what is being contrasted is what those runtimes
  permit rather than what a program of theirs prints. **Reworded at
  rp01** to "run the same workload against Rust's `Arc<Mutex>`, and
  weigh it against what Erlang's copy and Go's share permit" — the old
  wording promised three programs running and one runs.
- **bs08:** the sprint's four chapters map to 18–21 unchanged; §21.5
  ("where C wins today") is a first-class section, not a caveat box, and
  its regenerated-from-CI requirement is inherited from the sprint file.
- **bs08 (what shipped, 2026-08-11):** chapter 18 ships with all four
  sections and the Part 4 opener at its head; chapters 19, 20 and 21 are
  **held whole**, with the measured reasons in HOLD notes in their stubs
  and in `book/ch18.md`'s ledger. The one-line version: the comptime
  engine is real and the reader can run every verdict in chapter 18,
  while the perf half of the part has no instrument — the four I15
  contract attributes parse and are verified by nothing, `wolf bench`
  answers `not yet`, and `wolf build --release` answers that v0 has
  exactly one tier. Three sections' promises are reworded above, all in
  chapter 18, which has never shipped and whose anchors have never been
  published (the licence bs07 and bs10 took):
  - §18.1's promise loses "inputs are hashed, not forbidden" — the
    declared-build-inputs half of hermeticity is the package manifest's
    story and belongs to chapter 24 — and gains the honest source of the
    reader's confidence: the compiler's refusals are what prove the
    evaluation happened at compile time. There is no positive witness for
    a fold at this pin, because the folded value is not handed to the
    lane that executes the program (ledger, third row).
  - §18.2's promise loses `Soa[T]`. `typebuild` exists in the evaluator
    with no surface spelling for the `(name, type)` pairs it consumes,
    and there is no place projection, so the I9 worked example cannot be
    written; the section teaches types-as-values through `typeinfo`,
    `implements`, and the comptime `assert` witness instead. The same
    gap holds §21.3.
  - §18.3's promise loses test-table expansion — `wolf test` discovers
    zero-parameter `fn test_*` and expands nothing — and keeps the two
    mechanisms that are real: the f-string spec is read during
    compilation (E0412 on a misspelled one) and const-generic equality
    ring-normalizes at a documented line (E0707 at its boundary).
  Exercise 18-6 is printed in §18.4 rather than the §18.3 the generated
  index assigns it; §18.3 prints no exercise, and the two stems it wants
  are named in the ledger for the editing pass.
- **bs10 (superseded):** the earlier delta compressed a capstone into
  one chapter (26) with seven milestone sections. The single-capstone
  plan is retired at the sprint's own instruction (2026-08-11 user
  decisions): Part 5 is now **Projects** — five guided builds, the solo,
  and the coda, chapters 26–32 — and the monolith survives as chapter
  31, the one project the reader builds with no walkthrough.
- **bs10 (gates, 2026-08-11 — SUPERSEDED at the bs10 pin bump):** the
  earlier note recorded P1–P3 as undraftable, because at wolf-lang
  `f0da6e6` and lupin 0.1.4 the `str` method surface was typed in sema
  only, `fs_read_text` was refused in native lowering, `List` did not
  lower, and interpolating a `str` *value* was refused — so a one-line
  program that printed a word it had read could not be built. That
  finding was correct and it is now history: the wave-four close
  (wolf-lang `13b811f`) lands all 21 `str` methods, the `List`
  operations, value-position interpolation with format specs, and the
  nine `fs_*` builtins in native lowering. Chapters 26, 27 and 28 ship.
  The note is kept rather than deleted because it is the record of a
  gate holding, which is the mechanism the sprint contract depends on.
- **bs10 (what landed with the scaffolding pass):** the C contrast
  dialect the sprint's Mechanics section calls for (`cargo xtask
  contrast` compiles `samples/contrast/*.c` with `-std=c99 -Wall -Werror`
  and executes every case in `samples/contrast/cases.toml`, asserting
  stdout, stderr and exit status), the three C twins for P1–P3 as
  original K&R-idiom implementations with eleven asserted cases between
  them, their PERMISSIONS.md rows (§2, K1–K3 — `planned` until the
  chapters printed them, `placed` since), the Part-5 restructure, and the
  solutions exception narrowed to chapter 31.
- **bs10 (what shipped, and on which implementation):** the three
  side-by-sides do not all run on the same tool, and the chapters say so
  where a reader can see it (a console block names its command) without
  ever naming a schedule.
  - **Chapter 26, `count`: compiled.** `wolf build count.lu && ./count`
    is the chapter's transcript. It HAD to be until lupin 0.1.36:
    `fs_read_text` was the compiled column's and the reference
    interpreter had no filesystem, declining the effect rather than
    mocking one. is48 implements the fs tier over real files and that
    reason is gone — chapter 26's programs were measured running
    byte-identically on the interpreter at bs46. The chapter's `wolf`
    fences still carry no `run` directive, which is now a choice
    nobody has revisited rather than a limit; they are checked by
    `conform-run`, and the console blocks assert the output. Filed as
    the graduation this repository has not taken yet (wolf-book#50).
    TAKEN at bs49: the three bare fences carry `run(…)`, measured
    byte-identical on both machines, and the transcripts stay compiled
    by decision, because the chapter's comparison is two built binaries.
    `read_line`
    remains the interpreter's one decline here, for want of a pinned
    clause naming an injectable stdin.
  - **Chapter 27, `rpn`: both.** Identical five-line output under
    `lupin rpn.lu` and `wolf build rpn.lu && ./rpn`, both replayed by CI.
    §27.5 is built on that fact, and the reason it is available is that
    `rpn` has no effects.
  - **Chapter 28, `wordtree`: both, since the 0.2.42 pin.** It was
    interpreted until then. Native lowering first refused the recursive
    mutating insert's `mut` through a nested place (`add(mut n.left[0],
    w)`, "`mut` arguments beyond local places", c06), and later push's
    plain copy of a `Node` that holds two `List[Node]` («`copy` of a
    value nested this deep»). wolf 0.2.42 stores a pushed value that
    nothing else holds as it is. The program and its five exercises then
    ran byte-identical on both machines (28-4 to the same `bounds` trap),
    and their fences graduated to `run(…)`. The chapter's ledger rows
    are closed.
- **bs10 (the tree's shape, recorded because it was not a free choice):**
  chapter 28's node is `struct Node { word: str, count: int, left:
  List[Node], right: List[Node] }`, with an absent child spelled as an
  empty list. That reads well — it is `NULL` without a null, and §28.2
  makes it the section's first point — and it was also the only shape
  available. `l[i] = v` is `NotYetCheckable` on **every** lane
  ("assignment through this place", s17), so an index-linked arena cannot
  patch a parent's child index after the child is pushed; and `Pool[T]` +
  `handle T`, the language's designed answer and the one chapter 8
  teaches, is refused by native lowering and, under lupin, a field write
  through a pool index "does not denote a place at run time" (the blocker
  exercise 8-7 has held on since bs04). Three spellings of one structure,
  none complete. A future author with any of the three closed should
  re-read §28.2 before assuming the list-child shape is load-bearing.
- **bs10 (no argv — the part's largest honest cost):** there is no way
  for a wolf program to read its command line at this pin. `fn
  main(args: …)` is rejected at the entry-signature check, `env_var` is
  typed and implemented by neither lane, and no `argv` name exists in
  the prelude. All three projects therefore hold their input as data:
  `count` writes and reads the two files it counts, `rpn` and `wordtree`
  carry theirs as literals. §26.5 charges the reader for it in the
  honesty section — as a property of the two listings, never as a
  schedule — and chapter 26's ledger carries it as the part's
  highest-priority row. The sprint's acceptance sentence ("every project
  produces a useful, self-contained binary") is met on
  *self-contained* and strained on *useful*.
- **bs10 (§27.4's dispatch, and a compiler bug):** the TOC promise reads
  "the operator dispatch as a `match`", and it is a `match` — over the
  operator's **byte**, with the character in a comment, because `match`
  on `str` literal patterns is broken: the reachability analysis reports
  every string arm after the first as unreachable (`warning[E0802]`,
  naming the first arm as already covering them) and native lowering
  then refuses the construct. Under lupin the same program evaluates
  correctly. §27.4 states on the page that the C's `case '+':` is the
  better spelling, which is the honesty rule doing its job; chapter 27's
  ledger carries the defect as its top row. Fixing E0802's string case
  would let the section be rewritten with `"+" =>` arms and would remove
  the ugliest four lines in the part.
- **bs10 (two extensions the contract names and this sprint could not
  set):** P2's "variables" extension wants a name-to-value table, and
  `Map` is a prelude name with no signature on either lane, so exercise
  27-8 is a *design* exercise that sketches it and says what a reader can
  build today. P2's "REPL loop" is buildable — `read_line()` lowers
  natively — and is not *showable*: a ```console block is replayed by
  `xtask` with stdin null, and an interactive transcript interleaves the
  reader's typing with the program's output in a way a replay rig cannot
  separate. P3's `-n` extension is set (exercise 28-3) without the
  contract's `std.sort`, which does not exist; `List` has no
  `sorted`/`sorted_by` on either lane, so the solution is a selection
  walk.
- **bs10 (machinery added, so a future author does not rebuild it):**
  two doc-truth checks landed with these chapters. `cargo xtask
  contrast` now checks a new fence dialect, ```` ```c-run,from(<case
  name>) ````, against `samples/contrast/cases.toml`: the printed
  transcript is derived from the case alone — the prompt from the file
  stem and argv, the body from the asserted streams, the exit status when
  it is nonzero — so a side-by-side's C half is as rot-proof as its wolf
  half. `cargo xtask verify-docs` now (a) recomputes every `<!-- WC
  (verify-docs): path=N … -->` claim, which is how "line counts come
  from `wc`, not from vibes" is enforced rather than promised, and (b)
  requires each `samples/projects/<name>/<name>.lu` to appear verbatim
  in the concatenation of its chapter's wolf listings, so the on-disk
  program and the printed program cannot drift.
- **bs10 (Part 5's reference budget, spent one of three):** chapter 28
  carries the part's single dark-Romantic placement for chapters 26–28
  (Mahler's Ninth, at the head, public domain and untracked in
  PERMISSIONS.md by design). Chapters 26 and 27 carry no epigraph and no
  in-prose simile. The part's one Cage placement and its second
  dark-Romantic placement are unspent and reserved for the solo and the
  coda, as the sprint contract sets them.
- **bs10 pass two (what shipped: the coda only, and the pin did not
  move):** this pass verified all four remaining gates by building and
  running their programs, and shipped the one that is open at a pin the
  book can adopt.
  - **Chapter 32, the coda: shipped, interpreted.** The allocator runs
    under `lupin allocator.lu`, and `wolf audit-surface ./allocator.lu`
    runs on either lane because the audit reads source. `wolf build`
    produces no binary: `as *i64` is refused by native lowering
    ("raw-pointer casts (unsafe-tier WIR ops, deferred from s26)") and a
    store through a raw pointer is refused separately ("index writes
    outside List (raw-pointer writes c10)"). This is exactly chapter 9's
    situation — its one native transcript is §9.1's cast-free
    `malloc`/`memset`/`memcpy` sample, and everything downstream of a
    cast is the interpreter's — so the coda inherits a lane the book
    already stands on rather than opening a new question.
  - **Chapter 29, `tinyvm`: held, and the gate is closed on both lanes.**
    Measured with chapter 8's own spelling (`region h: pool(Cell) { var
    heap = Pool[Cell]() … (mut heap).reserve() / .init(h, …) / heap[h] }`):
    native lowering refuses the constructor ("Pool/shared constructor
    lowering (runtime shapes, c06)"), and under lupin a field write
    through a handle is `heap["handle#0[0]@0"].value does not denote a
    place at run time` — the blocker exercise 8-7 has held on since bs04.
    A VM heap whose objects are mutated behind generational handles
    therefore has no spelling that executes anywhere, which is the
    chapter's central mechanism and its §29.3–29.4. Monomorphization is
    the second half: a generic function is refused natively whether the
    type argument is written (`pick[int](a, 0)` → "a generic function
    used as a value (s16 comptime)") or inferred (`pick(a, 0)` →
    "generic-function lowering (monomorphization)"). Chapter 28's ledger
    predicted this row; it is now measured rather than inferred.
  - **Chapters 30 and 31, `pargrep` and `logden`: held on the pin, not on
    the surface.** The surface is real and both programs were built and
    run. What blocks them is that the book cannot adopt a pin that
    carries native concurrency: at the latest green trunk sha the
    compiler **ICEs** on `book/ch12.md`'s two-`timeout`-`select` sample
    (WIR dominance verification — the timeout sentinel CSE'd across
    select arms), which aborts `cargo xtask samples` outright, and
    `book/ch15/s5` regresses from compiling to `fail(E0402)`. Both are
    shipped Part-3 samples and both are correct wolf, so the book waits
    and the toolchain hurries — there is no third option (TONE.md §Tense
    discipline). `book/ch32.md`'s ledger carries the minimal ICE repro,
    the verified `pargrep`/`logden` designs, the three conservatism edges
    that shaped them (no `s.spawn` in a loop; channel payloads of one
    word; a `channel[T]` parameter loses its methods), and the X12
    finding that `--replay` does not reproduce a native interleaving.
    Nothing in chapters 30 and 31 needs re-designing when the pin moves:
    it needs typesetting.
- **bs10 pass two (P5 has no C twin, and it is the rig, not a judgment
  about C):** the sprint's Mechanics section gives the C dialect to the
  three K&R side-by-sides and calls P4 and P5 "designs C could not host".
  The narrower true statement, measured: a parallel grep in C is a
  pthreads program; `cargo xtask contrast` compiles every twin with one
  hard-coded flag set (`-std=c99 -Wall -Werror`, no per-file flags) on
  ubuntu, macOS **and windows**; there is no pthreads on the third.
  A pthreads twin *does* compile and link under exactly those flags on
  linux/glibc, which is the trap — it would pass locally and fail one CI
  lane. `<threads.h>` is C11 and absent on macOS; `fork`/`pipe` do not
  survive strict `-std=c99`. So PERMISSIONS.md §2 stays at three K&R rows
  and the part stays at three side-by-sides. A future author who wants
  the twin needs a per-file flags channel in `cases.toml` and a decision
  about the Windows lane, in that order.
- **bs10 pass two (argv exists, and the part's largest cost is dated):**
  the "no argv" delta above is superseded on trunk and not yet in the
  book. `env_args()` returns a `List[str]`, lowers natively, and both
  `wolf run p.lu a b` and `./p a b` deliver real arguments (verified).
  The pin that carries it is the pin the ICE blocks, so §26.5's
  input-surface paragraph and chapter 26's first ledger row stand for now
  and both want revisiting the day the pin moves — as does the sprint
  acceptance sentence they strain against.
- **rp01 (chapter 13 ships one section of two, 2026-08-11):** the
  chapter's gate opened halfway. E1101, E1102 and E1103 all exist now,
  in **both** implementations, with the same codes, clause tags and byte
  spans — so §13.2 is writable and is written. `par` still has no
  surface in either tool, so §13.1 is held.
  - **The numbering does not close up**, which is the opposite of the
    licence bs07 took for ch17's chaos section. It cannot: `book/ch06.md`
    §6.5's boxed promise names §13.1 as the place the wordcount's
    one-call diff gets checked, and that box is shipped, reader-facing
    text. So §13.2 keeps its number, §13.1 stays vacant, and `par`
    arrives in the slot ch06 already points at. Nothing is renumbered
    and no shipped page is edited to make room. The held row above
    carries a `(held)` prefix because `verify-docs` matches TOC rows
    beginning with a dotted number against `## N.M` headings, and a
    shipped chapter must not render an empty section; dropping the
    prefix and writing the heading is one edit when the surface lands.
  - **The chapter is retitled** from "Parallel iterators" to "Dividing
    one job". A title naming a construct the chapter does not contain
    is a promise by another spelling, and the new title is true both
    now and after §13.1 lands. The chapter had never shipped, so the
    title was free (the licence bs07 and bs10 took).
  - **Exercises:** five of eight printed — 13-2, 13-3, 13-4 in §13.2 and
    13-5, 13-7 in the chapter batch. 13-1 and 13-6 hold their
    `samples-pending.toml` rows on `par`; 13-8 is a design stem about
    `par`'s decomposition contract and is written, on file, and not
    printed. 13-2 is printed in §13.2 while the generated index assigns
    it to §13.1 — the ch18 precedent (18-6).
  - **13-3 was rewritten at this pin, not re-blessed.** Its second half
    used to turn on lupin *running* the racy program to a silently wrong
    exit 0; lupin now rejects it statically, so the exercise's subject
    changed from a differential to an agreement, and the stem asks about
    the one thing that still differs (how much output each tool gives
    for two offending spawns).
- **rp01 (the promise ledger):** four recorded TOC rewordings landed —
  §10.2 and §11.3 (bs06's rows, named by the contract) and §15.2 and
  §16.3 (bs07's, which the contract did not name; taken because the
  sprint goal is a clean ledger for bs11 and both rows were pure
  wording reconciliations still true at this pin). Not closed, and why:
  ch06 §6.5's box (audit row 26) is untouched — it is `par`'s, its
  pointer is correct, and rp01's gate did not open on `par`; and bs08's
  reword-not-edited row, ch10 §10.1's "Part 4 asks it", stays
  outstanding because chapters 19–21 are still held.
- **bs09 (what shipped, 2026-08-12):** the sprint's four chapters map to
  22–25 unchanged in subject. Chapter 22 ships whole; chapter 24 ships
  whole; chapter 23 ships **two sections of four**; chapter 25 is **held
  whole**. The one-line version: the package manager is real and the
  reader can run the manifest, the tree, the ledger, the capability tree
  and the acquisition gate, while the three things the other two
  sections need — version arithmetic over registry dependencies, a std
  on the page, and a publish client — do not exist at the pin.
  Section-level deltas, all recorded because the anchors had never been
  published:
  - §23.2 and §23.4 are held with their numbers reserved, following
    ch13 §13.1's mechanism rather than ch17's renumbering: the two
    sections arrive in the slots the part was planned around, and
    nothing shipped has to be renumbered when they do. Their TOC rows
    carry the `(held)` prefix and the chapter renders no heading for
    them.
  - §23.3's title loses "and the log". `wolf_pkg::log` pins the
    transparency-log record format and no verb reads or writes it, so a
    section titled for the log would promise a mechanism the reader
    cannot reach. What the section does teach — the ledger's format, its
    byte-stability, the source-filtered tree hash, and the refusal when
    bits move — is all real. Exercise 23-5 was rewritten to ask about
    the ledger's protection and its boundary rather than about the log's
    guarantee.
  - §22.2's promise gains "down to the export hash that proves it":
    `wolf interface` prints a module's `export_hash` over its `pub`
    surface, and that number is the mechanical form of "the split is
    invisible to importers". It is also the pointer chapter 25 owes
    when its gate opens, since semver-with-teeth is computed against it.
  - §22.3's promise gains the witness. The comptime fold reaches a
    running program at this pin (it did not at bs08's), so the registry
    is a real transcript rather than a sketch, and the `assert` that
    fails the build when the table is the wrong shape is the section's
    second half.
  - **Two exercises flip and three more do**: 22-7 and 24-6 leave
    `EXERCISES-PENDING.md` as real runs, and ch18's 18-3, 18-5 and
    18-11 leave `samples-pending.toml` as reported FLIPs — the fold
    executes now. All five run under the compiler, which needed a
    runner lane: `wolf-run(exit=N[, stdout="…"])` is a new book-side
    check directive meaning "the compiler builds this and runs the
    binary", for the programs only one implementation executes. It
    exports to wolf-lang's corpus as an ordinary `run(…)`, because which
    lane ran a program is this repository's bookkeeping.
  - **Machinery added:** ```` ```console,in(pkg/name) ```` stages a
    fixture tree under `samples/pkg/` into a private copy and replays
    the block inside it (multi-file and multi-package walkthroughs are
    checkable at all only this way; `wolf add`/`update` rewrite the copy
    and the fixture stays pristine), and a fence carrying `file(path)`
    quotes a fixture file instead of declaring a standalone program, so
    a page and a project cannot drift. Thirteen fixtures under
    `samples/pkg/` back chapters 22, 23 and 24.
  - **Not shown, and why** (full measurements in each chapter's ledger):
    the hostile-dependency refusal (E1503) and the comptime ambient-IO
    refusals (E0701) are real and are printed as catalog entries rather
    than rendered diagnostics, because both rendered notes carry a
    campaign id in reader-facing text — ch18's E0701 row, one code
    later, and two one-line fixes away from three more transcripts. The
    capability *enforcement* diagnostic (E1504) needs a std facade on
    the page and the book pins no std.
- **rp02 (the pin moves and Part 5 closes but one, 2026-08-12):** the
  deliberate deviation recorded at bs10's pin note is over. The
  select-arm dominance ICE is fixed by the compiler's mid-end, the book
  adopts the newest green trunk sha and lupin v0.1.9, and the two
  chapters that were held on the pin rather than on their surface ship.
  What moved, item by item, because a bump is only honest if every flip
  is named:
  - **Chapter 30, `pargrep`: shipped, compiled.** The whole chapter was
    the compiler's column — the project reads files and the reference
    interpreter had no filesystem by design, so the `wolf` fences carry
    no `run` directive (that lane is lupin's) and the console blocks
    assert the output, exactly as chapter 26 does. The REASON retired
    at lupin 0.1.36 (bs46): the fs tier landed at is48, and the
    chapter's one directive-carrying fence plus its three exercises
    were reported as FLIPs and graduated to `run(…)` on both machines.
    The bare `wolf` fences and the `wolf build` transcripts are
    unchanged and are now a presentation choice. bs49 made it
    (wolf-book#50): the one bare fence left carries `run(exit=0)`, both
    machines run it, and the transcripts stay compiled for §30.3's
    reason. Everything the bs10
    hold note recorded was re-run at the adopted pin and none of it
    moved: the 97-line program, the two transcripts byte-for-byte, two
    hundred consecutive runs at one output hash, one `stdout_sha256`
    across six seeds.
  - **§30.5's promise is reworded**, and this is the sprint's one TOC
    promise change. It read "reproduce a parallel run exactly (X12)".
    Measured at this pin it is false in the wide reading and true in a
    narrow one: a fixed seed reproduces the runtime's own coin flips —
    two ready `select` arms replay identically, eight of eight, in both
    directions, and different seeds pick different arms — and does not
    reproduce an interleaving. Twenty seeded runs of an arrival-printing
    program gave three distinct outputs; twenty seeded runs of `pargrep`
    gave one. The section is written on that pair, and the promise now
    names what the seed does. The chapter had never shipped, so the
    wording was free (the licence bs07, bs10 and rp01 took).
  - **`wolf test --schedules` moved the wrong way and is not in the
    chapter.** At the candidate sha bs10 measured, an exploration over
    an order-dependent assertion found the divergence in two of three
    tries. At the adopted pin, a test body carrying structured
    concurrency reports `unsupported (structured concurrency in checked
    execution)` — a scaffold refusal, which TONE.md §Tense discipline
    forbids teaching — while the command still prints its "reproduce any
    run with --replay=SEED" line. §30.5 therefore uses `wolf conform-run
    … --seed=N --native`, which is the vocabulary chapters 13 and 17
    already established with `lupin conform-run … --explore=N`. Filed at
    full volume in chapter 30's ledger.
  - **Chapter 30 has a second program on disk**,
    `samples/projects/seqgrep/seqgrep.lu`, and it is the chapter's
    honest control. Part 5's rule is two columns with the line counts
    printed; chapter 30 has no C twin (the pthreads/Windows measurement
    bs10 pass two recorded is unchanged), so the columns are wolf against
    wolf. The verdict is a **non-win**: 57 lines sequential against 97
    parallel, seventy percent more, to search eight lines of log. §30.4
    says so before it says anything else, and names where the forty
    lines went — three to the concurrency, thirty-seven to the shard
    count being a constant.
  - **Chapter 31, the solo: shipped, and it prints no program.**
    `samples/projects/logden/` deliberately does not exist, because
    `verify-docs` would then require the chapter to print its own
    solution. Each milestone publishes an input and an expected output
    instead, produced by a reference implementation kept outside this
    repository and run at the pins — six programs, one per milestone, M6
    hashed over a hundred runs to one value. That is the honest form of
    an unpublished answer, and the price of the exception is that nothing
    in CI can re-derive those transcripts.
  - **Chapter 31 spends Part 5's Cage placement** ("Back Against the
    Wall.", PERMISSIONS.md row 6), which is where bs10 reserved it. Part
    5's reference budget is now closed at three: Mahler's Ninth (28),
    Tchaikovsky's Sixth (32), and this one. Chapter 30 carries no
    epigraph and no in-prose simile.
  - **Chapter 29, `tinyvm`: still held, and its hold note is re-stated
    from fresh runs rather than inherited.** All four measurements
    reproduce at the adopted pin: `wolf build` refuses the `Pool`
    constructor ("Pool/shared constructor lowering (runtime shapes,
    c06)"), lupin refuses the field write through a handle
    (`heap["handle#0[0]@0"].value does not denote a place at run time`,
    exercise 8-7's blocker since bs04), and monomorphization is refused
    natively in both spellings while lupin evaluates both. Native
    concurrency and the mid-end touch none of it. The surviving gate, in
    one line: `Pool[T]` construction in native lowering, and a field
    write through a handle in the interpreter's std subset — the chapter
    needs one lane where both work, and there is none.
  - **Chapter 26's argv row is closed and §26.5 is rewritten.** The "no
    argv" delta above is now history in the book as well as on trunk.
    The paragraph used to end "no amount of the rest of this book makes
    those four lines better than the C's one", which is false at this
    pin; it now records the four `push` lines as a choice this listing
    made (a binary that runs before the reader has written it a file) and
    tells the reader to take the names from `env_args()` when they build
    the tool for real. `count` itself was **not** re-cut onto
    `env_args()`: the edit moves a shipped listing, its on-disk program,
    its `wc` claim, three console transcripts and two measurement
    paragraphs, which is a chapter-sized change in a sprint whose subject
    was two other chapters. Recorded as a papercut in chapter 26's ledger
    so the next pass does it deliberately.
  - **One sample moved, and it is the pin's only book-visible cost.**
    `book/ch15/s5` — exercise 15-2's program — reports `E0402` under the
    compiler at every sha carrying native concurrency: `w.link()`, the
    one-argument spelling §15.1 teaches, is missing from sema's proc
    method table, while `wolf_rt`'s own `link` doc-comment names it and
    lupin implements it. The fence gains the `run(exit=1)` directive its
    stem already named (`*(comprehension · lupin)*`), which is the lane
    the whole chapter runs on and a stronger check than "compiles clean".
    No reader-facing text moved. Filed in chapter 15's ledger.
  - **Nothing else flipped, and that was checked rather than assumed.**
    `par` is still absent (chapter 13 §13.1 stays vacant, exercises 13-1
    and 13-6 stay pending), `--chaos` is still rejected (chapter 17 stays
    at three sections, exercise 17-6 stays unprinted), `wolf bench` still
    answers `not yet` (chapters 19–21 stay held), and the ch05, ch07 and
    ch08 pending rows are unmoved. The runner reports five pendings and
    zero flips. The seven diagnostic snapshots bs10 pass two predicted
    would drift did not: the mid-end changed no diagnostic the book
    prints, and the suite needed exactly one `--bless`, for chapter 30's
    new E1012 sample.
  - **Three defects were found by writing the chapters, and all three are
    in the ledgers at full volume.** The one that matters most is
    chapter 13's: `E1101` catches an assignment to a captured binding and
    does not catch `(mut xs).push(1)`, so two tasks writing one captured
    `List` compile clean on both implementations — and then disagree
    about the program's meaning (natively the parent sees both writes,
    under lupin it sees neither). §13.2's "declining to compile the shape
    a race is made of" is the sentence at risk; it was not edited,
    because a caveat about a checker gap is what the ledger exists to
    keep out of the reader's text. The other two are chapter 30's: a
    single-arm `select` in a loop whose body assigns outward ICEs the
    backend, and `print` is not atomic across tasks — four tasks tear
    each other's lines, which exercise 30-5 turns into the lesson that a
    pipeline's last stage should be sequential.
- **bs11:** back matter gains an explicit Appendix D (spec
  cross-reference), which bs11's checklist implies ("claims traced to
  spec clauses") but never lists as an artifact. The index doctrine
  (section numbers as anchors) is stated here and in DESIGN.md so bs11
  inherits it rather than deciding it.
- **bs11 (what the editing pass did, 2026-08-12):** the pin moves to the
  newest green trunk sha and lupin stays at v0.1.9; the whole suite is
  green at the bump. The back matter is written: Appendix A is generated
  from the pinned spec's `grammar.ebnf`, Appendix B closes the twelve
  trap kinds, Appendix C lists the 47 diagnostic codes the book prints
  against the compiler's own catalog summaries, Appendix D maps book
  section to spec clause, and the glossary, index, errata page and
  Solutions page are real. Back matter gains an **Errata** page, which no
  earlier plan lists: the colophon promised an errata address and the
  address needed a page to point at.
  - **The five held chapters and the two held-section chapters now say
    so on their own pages.** A reader who lands on chapter 19 used to
    find a title and three empty headings. Each held chapter carries one
    short note, present tense, no schedule: what the chapter covers, what
    the toolchain does not do, and where the material that *is* here
    lives. Their section headings are deleted and their TOC rows carry
    the `(held)` prefix, which is the mechanism §13.1 and §23.2 already
    used — so numbering is reserved rather than rendered empty, and
    `verify-docs` enforces the pairing.
  - **The Solutions page publishes only printed exercises.** 214 of the
    275; an exercise whose section is held has no reader-facing stem, so
    publishing its answer would answer a question the reader was never
    asked. `verify-docs` fails the build if a printed stem has no
    published solution, which is the check that makes the policy real.
    The page is generated, so the samples runner skips extracting it (the
    corpus it comes from is executed directly) and says so on every run.
  - **Exercise 5-8 is unprinted and 16-9 is printed.** 5-8's stem carried
    a blocker note, an owner and a sprint id in the reader's text, and its
    subject is the combinator chain that does not exist; the stem is held
    with the rest of that surface. 16-9 was written, green, and printed
    nowhere with no hold recorded — it now ends §16.3, and E1102's
    rendered text is a new reviewed snapshot.
  - **§13.1's dangling pointer is gone.** ch06 §6.5's boxed promise
    pointed at §13.1, a section that renders no heading, and named the
    sprint that would cash it. It now points at chapter 13, which exists,
    and keeps the falsifiable half ("if parallelizing this program turns
    out to need a rewrite, the claim was false and the book will say
    so"). Audit row 26 closes as a rewording.
  - **The remaining rp-std deferral prose is gone from the pages, and the
    gaps behind it are not.** Five sentences in ch04, ch05 and ch06 said
    "at this pin", "a feature away", or promised a run that does not
    exist. They are rewritten as statements about the language and the
    two implementations. What survives is structural and named: §5.1's
    `Set` demo, §5.2's refused chain, §5.4's absent-key discipline and
    the ch06 capstone's shape, all four measured again at this pin (a
    hashed set does not construct, no combinator resolves, and
    `m[k] += 1` works on a present key and not an absent one).
  - **Two chapters' transcripts are shorter because the compiler got
    politer.** The diagnostics polish upstream dropped the repeated note
    from a second occurrence of one code (ch13's snapshots, ch27's
    console block, which gains one sentence about it), dropped a sprint
    id from `audit-surface`'s header (ch32, twice), and closed a failed
    build with a pointer at `wolf --explain` (ch01). All four re-captured
    from real runs.
  - **Terminology:** "thread" no longer stands in for *task* (ch08 twice,
    ch09 twice, ch10, ch30), "error union" no longer stands in for *row*
    (ch10), a trap is not called a panic (ch12) or a crash (ch06), and the
    six core terms are italicized once each — *region*, *task*, *proc*
    and *channel* each lost a second italic, and `imm` lost one 22
    chapters after its introduction.
  - **Cross-references:** the front matter's Go on-ramp pointed at
    chapter 11 for material that starts at chapter 10, its C on-ramp
    pointed at chapter 20 for the C membrane that is chapter 9, ch30
    credited chapter 11 for chapter 10's scope, ch31 cited a preface the
    book does not have, and the two front-matter pages disagreed about
    whether every exercise has a solution. All five corrected.
  - **Doc truth gained five checks**, because a hand-maintained appendix
    is a promise: every clause tag in reader-facing prose resolves against
    the vendored anchor set (with six named exceptions that Appendix D
    prints and CI holds to its length), every code the book shows has an
    Appendix C row and every Appendix C row is in the catalog, Appendix B
    carries the twelve kinds, every printed exercise has a solution, and
    the tense-discipline greps run in CI over prose with fences excluded.
  - **Print:** the typst converter learned markdown tables and the
    Solutions page's `<details>` wrappers. Tables used to reach the PDF as
    rows of pipe characters, which is what a print review is for. Long
    tool lines wrap inside their block rather than overflowing the
    measure, checked on the rendered artifact.
- **bs10 pass three (the pin crosses the conc and generics campaigns,
  2026-08-20):** wolf moves to 2c6980a — c19 (native concurrency
  complete: the release tier, loop-spawned procs) and c21
  (monomorphization) both closed upstream — and lupin stays at v0.1.10,
  whose version line names the previous pin; the asymmetry is recorded
  in `wolf-toolchain.toml` and re-closes at the interpreter's next
  release. The whole suite is green at the bump: 386 samples, 0
  failures, 0 flips, and — the first pin move with this property —
  **zero snapshot re-captures**: no diagnostic the book prints moved,
  and `wolf --version` still prints the 0.1.8 pairing line
  (wolf-lang#87), so even the colophon stands.
  - **Chapter 29's gate loses its second half, measured on the hold
    note's own spellings.** `pick(a, 0)` compiles, links, runs and
    prints 7 on both lanes; the explicit `pick[int](a, 0)` still
    refuses at resolve, recorded as the narrower surviving fact. The
    Pool constructor and handle-write refusals reproduce verbatim
    (the native one grew a parenthetical; same verdict). The chapter
    stays held on the genuinely-one-line gate: `Pool[T]` construction
    natively, a field write through a handle in the interpreter.
  - **Chapter 13's top ledger row half-closes and inverts.** E1101 now
    rejects the `(mut xs).push` capture across a spawn — wolf-lang#71's
    compiler half, fixed, and §13.2 keeps its claim with no caveat —
    while lupin 0.1.10 still runs the same program to a write-dropping
    exit 0. The divergence used to be "both admit it and disagree what
    it means"; it is now "one rejects, one loses writes silently",
    which is worse for the interpreter and filed as wolf-interp#30.
    The row narrows to that half. 13-1 and 13-6 (on `par`) did not
    flip; §13.1 stays vacant in ch06's reserved slot.
  - **The catalog and anchors grow, and the vendored spec follows.**
    Six new codes (E1015's retirement page among them — the compiler's
    first retired code keeps its number and says what replaced it;
    W1004 is the replacement), three new anchors (taskenv, procenv,
    the shebang clause). Appendix A is unchanged (the grammar did not
    move); `verify-docs` holds in both directions over the new list.
  - **Chapter 18's §18.3 clause narrows from "generic monomorphization"
    to const-generic elaboration** — monomorphization landed; the
    const-generic module still compiles-not-prints, same witness,
    narrower reason. One clause, no reader-facing structure moved.
- **rp02 (the pin catches the declaration, 2026-08-24):** wolf moves to
  fc7fdec (the post-M2 wave) and lupin to 0.1.13 (the is16 merge,
  859a23b); the pairing asymmetry the last two bumps carried is over —
  both version transcripts name the same pin, and the colophon's
  asymmetry paragraph is retired. What moved, item by item:
  - **Chapter 21 ships three sections of five.** The bs08 hold's tier
    and kernel objections were re-measured and are gone: `wolf build
    --release` builds and runs the saxpy, arena and overflow kernels,
    and lupin agrees on every byte. §21.1 (aliasing: restrict's
    unchecked promise against E1002's checked claim, C twins in the
    contrast lane), §21.2 (arenas: the 20,000-interaction count against
    the brace), §21.4 (the bill: the release binary trapping overflow,
    then the declared CI number quoted from bench/ritual-ledger.jsonl
    with provenance — geomean 1.080, HOLDS, third consecutive nightly,
    wolf-lang#89 — with both spent exceptions told as part of the
    story). §21.3 stays held (typebuild still has no surface spelling;
    re-verified, same E0201) and §21.5 stays held on the missing `wolf
    bench` (re-verified, byte-identical refusal); chapter 20's
    consequence ordering (write 20 before the loss table) now scopes to
    §21.5 alone. Exercises 21-1, 21-2, 21-3, 21-5, 21-6 and 21-9 print;
    21-9 is reworded for the edition (the falsifiability question now
    asks about the declared C gate the page prints). ch19 and ch20
    re-audited by command and held, transcripts refreshed in place.
  - **Chapter 8's two-windows sample is re-spelled at the bump.** The
    compiler now follows region provenance through aggregates (E1010
    catches a container-borne escape from an open scratch region) and
    lupin's is16 faults freed-region reads dynamically — the two
    machines moved together, and §8.6's sample now moves its value out
    by assignment before the push. The oldest ch08 ledger row (escape
    checking was static-only) closes; exercise 8-3's solution gains the
    dynamic-twin transcript.
  - **The wolf-run sweep: one graduation, nine holds.** Chapter 5's
    default-body fence graduates to the lupin lane (0.1.13 dispatches
    defaults through the implementing type). The nine surviving
    wolf-run sites hold with fresh dated reasons: the primitive-impl
    qualified call does not resolve interpreted, comptime is the
    compiler's engine by design (ch18 ×3, ch22), and the interpreter
    has no filesystem by design (ch30 fence and its three exercises).
    That last clause expired at bs46: lupin 0.1.36 has a filesystem,
    and the ch30 fence and its three exercises all graduated to
    `run(…)`. The comptime holds are untouched — D33's sandbox is a
    different claim and still true.
- **bs18 (the numbers teach, 2026-08-30):** Part 4's held pair is
  re-drawn and written. Chapter 19 is **Reading the release tier**
  (`--release` in reader terms, the emitted-IR ratio, the
  loss-reading discipline the compiler campaign practiced) and
  chapter 20 is **Perf contracts** (the old ch19 subject, moved down
  one). The re-draw's grounds, measured at the bs18 pins: `wolf build
  --release` compiles, links and runs the book's programs with traps
  intact (teachable), while the contract attributes still verify
  nothing and `wolf bench` still refuses (exit 2) — so the release
  tier teaches first, the contracts chapter teaches the language's
  real promises plus the measurement discipline and states the v1
  scope per R9, and the bench-diff reader chapter is retired from the
  ToC rather than held (its instrument has no landing to wait on in
  this ToC; the discipline it existed to teach lives in §19.3 and
  §20.2–20.4, and the loss-table section §21.5 keeps waiting on the
  instrument itself). Both chapters' old section numbering had never
  been published (held stubs since bs08), which is the bs07/bs10
  licence for renumbering their sections. The contracts exercise
  corpus moved whole to `principles/exercises/ch20/` (19-x → 20-(x+4),
  nine stems, still unprinted pending the checker); the bench-format
  corpus retired except the three discipline stems re-homed into
  ch19's set (EXERCISES-PENDING.md records both moves). The three
  ch05 exit-4 refusal fences (Set construction, the `sorted_by`
  chain, the map-index place) retire in the same wave with a
  re-teach: the surfaces are still absent at the pins, so the prose
  states scope and the scaffold refusals leave the pages (TONE's
  scaffold-output rule, the wave-19 packet's routing).
- **bs20 (the record on the page, 2026-08-31):** chapter 25 ships
  §25.3 alone, by the human's ruling — the bs09 "waits whole" posture
  is amended for this chapter, not retired as a rule. Grounds: bs19
  measured `wolf publish` writing the b3 transparency record at both
  pins, so the section's gate is open while §25.1/§25.2's stay shut;
  the section teaches the measured verb (record, bundle, static-log
  append, immutability refusal) against `samples/pkg/record` and
  carries the absent registry client as one R9 scope sentence. The
  reader-facing "this edition does not carry this chapter" stub
  retires; §25.1/§25.2 keep reserved numbers and `(held)` rows. The
  exercise batch stays unprinted: every §25.3 stem leans on a held
  subject (25-6 on §25.2's grading and the hosted registry, 25-7 on
  §23.2's MVS).
- **bs29 (the serving loop has no chapter, 2026-09-06):** wolf v0.2.5
  gives the toolchain `net_wait`, `net_listen_with`, `os_spawn_with` /
  `net_adopt_listener` and `os_cpus`, and with them the argument a
  serving loop is written from: a loop that WAITS costs about what a
  program that only sleeps costs, and a loop that LOOKS — a short
  deadline on the listener, another on every open connection, around
  and around — is descheduled about fifteen hundred times in five idle
  seconds to learn that nothing happened (measured on this repository's
  own probe at this pin; the numbers are in `wolf-toolchain.toml` and
  in ch11's ledger). bs29's contract asked for that paragraph and this
  ToC has no chapter to put it in. **The nearest section is §12.2's
  "The million idle connections", and it is deliberately not the
  home.** That section asks what an idle connection costs and answers
  it about the concurrency runtime — an arm in a wait set is a
  registration, not a task — over channels and timers, and it closes by
  handing throughput and latency to Part 4 by name. `net_wait` is the
  same argument about a different machine: it is what a program that
  spawns nothing has instead of a scheduler. Writing it into §12.2
  would put this edition's first socket call three sections after
  `select`, in a chapter that teaches no transport, and the honest
  ordering is a transport first and a serving loop after it. So the
  paragraph is ROUTED here and not written: it belongs to whatever
  chapter this book eventually gives the network, which is the same
  editorial call chapter 11's connection-pool row has rested on since
  bs27 and which no lane has made. Nothing in this ToC moves at bs29.
  Two consequences a future author should not have to rediscover:
  §12.2's closing sentence ("those are measurements, and Part 4 is
  where the book makes claims it can measure") is now a promise the
  toolchain can keep, and Appendix D's document table — corrected at
  this sprint from seven documents to the eleven the specification has
  — is the only route this edition gives a reader to the OS surface,
  because there is no builtin reference appendix and no plan for one in
  these pages.
- **bs30 (the serving loop gets a chapter, and it is numbered 33,
  2026-09-07):** the paragraph bs29 measured and routed is written, and
  the route it was waiting for is a chapter of its own. Chapter 33 —
  The serving loop — ships whole: a loopback listener and one
  connection, `net_wait` over a set, a one-process loop serving several
  callers with no task and no channel, and a prefork section that hands
  a listener to a child and reads what a lost accept race costs. It is
  this book's first transport and its first executed socket call.
  Three decisions a future author should not have to re-derive:
  - **The number is 33 and the position is the end of Part 4.** Both
    halves of that are deliberate and they disagree with each other on
    purpose. The subject is a systems subject and belongs in Part 4;
    the number could not be 26, because section numbers are the web
    edition's permanent anchors (DESIGN.md §3) and inserting a chapter
    there renumbers fourteen chapters, every `N.M` anchor under them,
    and every exercise identifier in Part 5. That is the same trade the
    specification makes in `[conf.anchor.stable]` and prices the same
    way. So the chapter grows at the end of the numbering the way §17.4
    is reserved to grow at the end of chapter 17, and it sits where it
    belongs in the reading order. `front/how-to-read.md` carries the one
    reader-facing sentence about it; nothing else in the book is
    renumbered, and no shipped anchor moved.
  - **§12.2 stays where bs29 left it.** The routing decision is
    unchanged and is now cashed rather than reversed: §12.2 costs an
    idle connection in the concurrency runtime and §33.3 makes the same
    argument about the kernel, with a paragraph in §33.3 naming §12.2
    so a reader who read that section meets the pair. The socket call
    did not move into the channels chapter; the channels chapter got a
    neighbour that earned one.
  - **The prefork block is a `wolf-run(…)` block, and one lane holds a
    refusal row.** Five of the chapter's six executed blocks are
    ordinary two-machine samples. The sixth hands a listener to a child,
    which the reference interpreter declines by name (it is a binary
    interpreting a program, so the child would be its own) and which
    windows declines by name (a socket there is not a small stable
    number a parent can pass by position). The chapter's ledger carries
    the measurement and `samples-os.toml` carries the lane row. A
    chapter that teaches prefork without ever running one would have
    been the alternative, and it was refused: the shape is executed on
    the two lanes that serve it and asserted on the one that does not.
- **bs31: a `run(…)` fence is a claim about both machines, and it took a
  reader to find out it was not.** wolf-book#9 arrived as a copy
  question — chapter 1's exercise 1-10 calls `row.to_int()`, and `wolf
  run` refuses it — and the interesting half was underneath: the samples
  runner had scored `run(…)` fences on `lupin` alone since bs00. The
  compiler was never asked. Everything the book had written about its
  own rig said otherwise (the delta above says "ordinary two-machine
  samples" in as many words), and nothing enforced it, so a chapter
  could teach a call one of the two implementations does not carry and
  stay green for the book's whole life. `principles/TWO-MACHINES.md` is
  the rule that came out of it, and three things a future author should
  not have to re-derive:
  - **The failure was not a wrong verdict, it was a missing one.** The
    compiler's refusal was never scored as a pass; it was never scored.
    That distinction is the reason the fix is in the runner and not in
    the manifests: no `samples-pending.toml` row and no
    `samples-os.toml` row could have caught this, because both answer
    questions about a sample somebody had already thought to run.
  - **`lupin-run(…)` is `wolf-run(…)` pointed the other way, and both
    are three-part promises.** The fence names the machine, the prose
    carries TONE's per-machine note, and the chapter's ledger carries a
    row with an owner. A one-machine block that has only the fence is
    quieter than the bug it replaced, which is the failure mode to
    watch for.
  - **Retirement is machinery, not memory.** A one-machine fence whose
    other machine starts serving the program is a FLIP — a hard error —
    so the pin bump that grows the feature is the commit that graduates
    the fence and retires the note. It is `samples-pending.toml`'s
    trick, applied to the axis nobody had spelled.
  - **The number was 133 of 478, and it is the reason to do this once
    rather than per chapter.** 28% of the book's runnable samples were
    interpreter-only across nineteen chapters, and every one of them had
    been green since the page shipped. The inventory, by construct and in
    the compiler's own words, is wolf-lang#268; each chapter's ledger
    carries its own share. A future author reading a `lupin-run(…)` fence
    should read it as ordinary bookkeeping, not as a chapter's failure —
    what is still owed, chapter by chapter, is the reader-facing
    per-machine note, and chapter 1 is the worked example of the finished
    form.
  - **The payoff arrived inside the same sprint, which is the argument
    for building it this way.** wolf 0.2.8 landed `str.to_int` mid-sprint
    and 27 samples across five chapters graduated back to `run(…)` — every
    one of them reported by the runner as a FLIP, none found by a person
    re-reading a chapter. That is the whole case for spending a commit on
    retirement machinery instead of a note in a sprint file: the tally
    goes down on its own, loudly, in the commit that moves the pin.
    133 -> 106 in one bump.
  - **Two of the 133 were mistakes rather than gaps, and both were
    invisible for the same reason.** Chapter 30's `select` block claimed
    an outcome `[conc.select.fair]` makes seed-dependent (the chapter's
    own prose said so, two paragraphs below the fence that contradicted
    it), and chapter 5's `best[T]` is a printed program the compiler
    holds illegal under E1001 and the interpreter runs to completion. One
    machine is a proofreader for the other, and the book had been
    publishing with one eye shut.
  - **The machinery has one blind spot and it is written down where it
    can be acted on.** The graduation probe asks `wolf conform-run`,
    which reaches a verdict without executing, so it can see a run claim
    retire and cannot see a TRAP claim retire. At the bump that took the
    interpolation and iteration families, 14 samples started running on
    the compiler and the runner reported 13; the fourteenth was chapter
    5's empty-`pop` block, a `lupin-run(exit=trap(bounds))` whose new
    answer is a `none` row and exit 0. It was found by probing all 107
    one-machine fences at both pins and diffing the tables by sample,
    which is the check that has to be run by hand at every bump until
    trap claims have machinery of their own. Re-measure the inventory;
    do not subtract from the last one.
- **bs42 (§5.5 split; §7.8 grown; one shipped anchor moved):** on the
  maintainer's reading ("Section 5.5 feels like a leap in difficulty,
  not only because of the struct showcase without ever having
  introduced wolf structs, but the prose feels light in addition"),
  chapter 5's trait section is split in two: a new §5.5 "Structs" on
  the receipt's `Row`, and §5.6 "Traits", which opens on §5.3's refused
  `total[T]` and the bound that repairs it (`[type.trait.op]`, s155).
  The anchor `ch05.md#5.5` therefore changes meaning — it was the trait
  section and is the struct section now — which is the one exception
  this document has made to "section numbers are permanent anchors",
  taken because the material at the old number was the defect and a
  §5.5 that is not about structs would leave the leap in place. `dyn`,
  the vtable, the cast-a-binding rule (E0810) and the impl on a
  primitive with the qualified call move to a new §7.8 "Deciding at run
  time", grown at the end of chapter 7 the way §17.4 and chapter 33
  were, because "a temporary has no home" is an ownership sentence.
  Exercises 5-9 and 5-10 go with them as 7-17 and 7-18; their old
  numbers are not reused (EXERCISES.md §1).
- **bs43 (the eleventh; generics whole in §5.6; the bare `if`; 5-7 -> 6-14;
  the sends):** the pin moves to the two release tags, wolf 0.2.11 and
  lupin 0.1.33. §5.6 takes the rest of generics on the maintainer's rule
  ("if we introduce generics we should cover the entirety in the whole
  section, not split it up across many chapters"): `best[T: Ord]`, `Neg`,
  a two-trait bound used in one body, and what no bound grants; chapter
  11's `[S]` paragraph cites the rule instead of teaching it. §3.2 gains
  the bare `if c then a else b` (wolf-book#30) and exercise 3-15; the
  insert renumbers `book/ch03/s7..s15`. Exercise 5-7's RPN evaluator is 6-14
  (wolf-book#35), the first under §6.2; the number 5-7 is reused the
  same day, on the maintainer's call, for a self-contained grade-book
  exercise in the same slot on §5.1–§5.4's tools alone (the one
  exception to EXERCISES.md §1, taken so the renumbering stays local). Every
  bare statement send the compiler names is `?` or `else { … }`
  (wolf-book#21), and §10.1 says why a task's tail needs neither. No
  section number moves and no shipped anchor changes meaning.
- **bs50 (§13.1 lands; the promise kept and half-corrected, 2026-09-17):**
  the pin moves to wolf 0.2.15 and lupin 0.1.37, `par` exists in both
  machines, and the slot rp01 reserved is written. Nothing is
  renumbered, which was the whole point of holding the number: ch06
  §6.5's boxed promise pointed at §13.1 for thirteen months of sprints
  and now resolves to a heading that is there.
  - **The box is corrected on §13.1's own page, not on ch06's.** It
    claimed "signature, types, `top`, and `main` all stand"; `main`
    does not stand, because `par` maps over a list and §6.5's `count`
    takes one `str`, so the split and the merge have to be written
    before one call can change anything. The merge loop is in the
    serial version too — it is what splitting costs, not what `par`
    costs — and §13.1 says so rather than papering it. ch06's box
    invited exactly this ("if parallelizing this program turns out to
    need a rewrite, the claim was false and the book will say so on
    that page"); it is not a rewrite, so the box stays, and the page
    that was promised carries the accounting.
  - **The section states the book's own numbers and they are not the
    compiler's.** On the macOS development machine (Apple M5 Pro, 18 logical cores, 12
    performance and 6 efficiency) the word counter parallelized by one
    call is **2.3x slower**, because `word.lower()` allocates per word
    and tasks contend on the native root arena's lock
    (`[conc.task.par.cost]`); 28.75 s of system time against the
    serial version's 0.02 s is the measurement that shows it. The same
    program with that one allocation removed is 11.4x faster, and a
    body that only computes is 16.6x. wolf-lang's changelog reports
    11.2x on sixteen cores for a CPU-bound map; that figure has no
    committed benchmark behind it, so the book measures its own and
    prints the shape that does NOT scale first.
  - **`(held)` comes off the row and the ch13 HOLD comment is deleted**
    with nothing in its place: the section's existence is the record.
- **bs67 (signals get a chapter, and it is numbered 34, 2026-10-16):**
  wolf-book#79 asked for a page on signals and process ids and left one
  question open: how a reader spells a meaning, when the prelude has no
  constant and the bundled std named nine of twenty. wolf 0.2.30 answers
  it: its archive bundles wolf-std `fd6bcdc`, whose `std.signal` names all
  twenty-eight meanings (ruling #74), so the chapter teaches by name and
  prints no bit and no host number. Three decisions:
  - **The number is 34 and the position is the end of Part 4**, by
    chapter 33's rule (bs30, above): a systems subject, and section
    numbers are permanent anchors. `front/how-to-read.md`'s one sentence
    names both late chapters.
  - **Every executed block is a `wolf-run(…)` block.** These are the
    book's first `use std.…` programs (wolf-book#45's third way out: a
    chapter grows a compiler sample needing a module the compiler
    serves), and the interpreter unpacked from its own archive has no
    std; the two programs that call builtins directly reach calls it
    declines by name, and §34.2 prints one refusal, replayed. Windows
    declines most of the chapter by the specification, declared row by
    row in `samples-os.toml`.
  - **The calls this release's std does not wrap are taught as
    builtins**, and the page says the wrappers ship with the next
    release: s236's ids and owners, s234's size, characters and wait.
    The chapter's ledger records that sentence's tension with TONE.md.
- **bs68 (the book at wolf 0.2.32, 2026-10-18):** two compiler releases
  land on pages that exist, and one section is added.
  - **§3.3 gains the shift rule** (wolf 0.2.31, the maintainer's ruling
    of 2026-10-14): a plain shift is arithmetic on its value and traps
    `overflow` like `*`; `wrapping[T]` is the machine's shift. Two
    `run(…)` programs, because lupin 0.1.54 mirrors the rule.
  - **Exit 71** is taught where the runtime's two start-up costs live:
    the readiness set in §33.3 (whose "the reactor is lazy" sentence the
    release made false, now in the past) and the signal hub in §34.1.
  - **§34.5 is new, not an insertion**: the group calls and the poll of
    the children are a section of their own at the end of the chapter,
    so §34.1–§34.4 keep their anchors. They are taught as builtins: the
    std this toolchain ships (wolf-std `d37c911`) does not wrap them.
    The same std DOES wrap the ids and the terminal calls that bs67's
    "ship with the next release" sentences named, so those sentences now
    name the wrappers; the waiver row moves to §34.5's one sentence.
- **bs69 (the book at wolf 0.2.33, 2026-10-19):** one compiler release,
  the std it bundles, and one section added.
  - **Chapter 34 moves to the std** wolf 0.2.33 bundles (wolf-std
    `cceda63`, ruling #85): §34.5's group calls, numbering and poll, and
    §34.3's ids and terminal calls, are taught through `std.process`,
    `std.signal`, `std.env` and `std.term`, with the builtins named
    underneath. The waiver sentence that said the std had no wrappers is
    out, and its ledger row closed. Two programs keep the builtin on
    purpose: §34.2's `alive.lu` (the interpreter's refusal by name) and
    §34.5's `nochild.lu` (the one program both machines run).
  - **§34.6 is new, not an insertion**: 0.2.33's five calls (one
    meaning's disposition, the end by a signal, the core siblings) are a
    section of their own at the chapter's end, so §34.1–§34.5 keep their
    anchors and their programs keep their sample ids. They are taught as
    builtins; the chapter's ledger dates the note.
  - **Exercises 33-5 … 33-7 and 34-5 … 34-7 link their chapter** in the
    solutions page (wolf-book#84): a batch under `## Exercises` is the
    chapter's, not the last numbered section's.
- **bs70 (the book at wolf 0.2.34, 2026-10-21):** one compiler release
  and one interpreter release, the std the compiler bundles, and two
  sections added.
  - **§34.7 is the fork's note, a section of its own at the chapter's
    end** (the book has no subshell chapter, and processes live here):
    `os_fork`, the parent's `(pid, h)` and the child's `(0, -1)`, what the
    child keeps (ruling #95), the `busy` rule, and the checked machine's
    `unsupported` as its own recorded `conform-run --json --checked`
    block. §34.1–§34.6 keep their anchors and their programs keep their
    sample ids.
  - **The editor's calls go where the terminal is, and the rest to a
    section of their own**: the mode's bits 5–7 and the restore at exit
    in §34.3 (two of its sentences were false at 0.2.34 as written), and
    the wait over several descriptors, the nanosecond clock, the save's
    syncs and the canonical path in §34.8, at the chapter's end (the book
    has no page on the file tree's durability or on a clock). All are
    builtins; the chapter's ledger dates the note that their wrappers are
    a later std's.
  - **§34.4 at v0.2.34 and lupin 0.1.55**: the table's new rows and the
    std column at `e036bec`; the interpreter's sentences that 0.1.55 made
    false (the listen, wait and raise, signal 0's words, §34.6's five).
  - **A console replay reads a signal's end as `128 + N`** (wolf-book#87),
    as a shell's `$?` does; §34.6 gains the row that shows it.
- **bs74 (the enum primer, 2026-11-04):** the book declared its first enum
  inside §5.6's `Ord` block and explained it in one sentence, and no page
  showed a payload, a bare arm, exhaustiveness over an enum, a method on
  one, its printed form, or its `==`.
  - **§3.5 Enums is new, at chapter 3's end and before its closing
    batch**, directly after §3.4's exhaustiveness lesson, which its own
    ledger had wanted taught over a closed set of names. It is the next
    free number, so nothing renumbers, and every fence in it is a
    `part(name)` fence, so no positional sample id in the chapter moves.
    The opening's `kind` answers a `Kind`; `Line` carries payloads, a
    guard and a method; E0301 and E0801 are each shown once, and `==` is
    shown refused. Exercises 3-16 and 3-17 are the next free numbers.
  - **Two pieces sit at the homes of what they need**: a generic enum in
    §5.3, where brackets are taught (a `lupin-run(…)` block with the
    per-machine note), and an enum's `impl Eq` in §5.6 beside `Row`'s,
    spelled with the page's local `trait Eq` as its other traits are.
    §3.4 keeps `int`.
  - **"Variant" is an enum's word now.** Three places that called a
    row's member a variant (6-2, 6-3, §27.3) say tag, and the glossary
    carries *enum*, *variant* and *method* at 3.5.
