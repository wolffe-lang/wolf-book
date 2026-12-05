# PERMISSIONS.md — the rights ledger

Two registers are tracked here, both for the same reason: they touch
material with a rights holder. §1 is the lyric-quotation ledger
mandated by TONE.md §4.2. §2 is the K&R attribution ledger mandated by
The Part 5 pass, which sets three of the book's projects beside their C ancestors.

Everything in this file is reviewed in full before any print edition.
The web edition carries the same discipline; "it's only online" is not
a legal theory we test.

---

## 1. Lyric quotations (TONE.md §4.2)

Song lyrics are copyrighted and lyric quotation is litigious even at
short length. Every quotation in the Cage the Elephant register is
logged here the same commit it enters a chapter.

Policy, restated from TONE.md so this file stands alone:

- Prefer **title fragments** and **near-title allusion**, which sit
  safer than verse lines. Direct quotes stay brief and attributed.
- At most one placement per part; five or six in the whole book.
- Always typographically distinct (epigraph position or a set-off
  attributed line), never load-bearing: delete the quotation and the
  page must still teach.

Status values: `planned` (worked placement exists in TONE.md, chapter
not yet written) · `placed` (live in a chapter) · `cleared` (reviewed
for the print edition) · `cut`.

| # | quotation | artist / work | form | placement | status | notes |
|---|-----------|---------------|------|-----------|--------|-------|
| 1 | "Ain't no rest for the wicked." | Cage the Elephant, "Ain't No Rest for the Wicked" | title fragment, epigraph | Part 3, chapter 17 head (`book/ch17.md`) | placed | The chapters 14–17 pass. TONE.md §4.2 worked placement 1. Title only, no verse; epigraph position, attribution flush right, and the two sentences of prose §4.2 specifies pay the double-take off ("the scheduler agrees … exists precisely to deny your program a quiet moment it did not order"). Part 3's single placement in this register; delete it and the chapter still teaches |
| 2 | "Trouble" | Cage the Elephant, "Trouble" | near-title allusion, set-off line | Appendix C intro (diagnostics) | planned | TONE.md §4.2 worked placement 2; allusion, no verse quoted |
| 3 | "Come a little closer." | Cage the Elephant, "Come a Little Closer" | title fragment, epigraph | Part 2, chapter 9 head (`book/ch09.md`) | placed | The chapter 9 pass. Title only, no verse; epigraph position, attribution flush right, and the first prose sentence pays the double-take off ("this chapter is about exactly how close we let it come"). Part 2's single placement in this register; delete it and the chapter still teaches |
| 4 | "Skin and Bones." | Cage the Elephant, "Skin and Bones" (*Social Cues*, 2019) | title fragment, epigraph | Part 1, chapter 2 head (`book/ch02.md`) | placed | The chapters 1–2 pass. Title only, no verse; epigraph position, attribution flush right, and the first prose sentence pays the double-take off ("a wolf string is skin and bones: bytes, and a length"). Part 1's single placement in this register; delete it and the chapter still teaches |
| 5 | "House of Glass." | Cage the Elephant, "House of Glass" (*Melophobia*, 2013) | title fragment, epigraph | Part 4, chapter 24 head (`book/ch24.md`) | placed | The chapters 22–25 pass. Title only, no verse; epigraph position, attribution on its own line, and the first sentence of prose pays the double-take off ("a wolf package is one — everything it can do to the machine that builds it is written in a file you read in a minute"). Part 4's single placement in this register; delete it and the chapter still teaches |
| 6 | "Back Against the Wall." | Cage the Elephant, "Back Against the Wall" (*Cage the Elephant*, 2008) | title fragment, epigraph | Part 5, chapter 31 head (`book/ch31.md`) | placed | `2ee7d8f`. Title only, no verse; epigraph position, attribution on its own line, and the first sentence of prose pays the double-take off ("that is where this chapter puts you, deliberately: a specification, six checkpoints, and no walkthrough"). Part 5's single placement in this register, reserved for this chapter since the Part 5 pass and spent the sprint it shipped. The joke lands on the authors' decision to withhold the walkthrough, not on the reader (TONE.md §2); delete it and the chapter still teaches |

Chapter 1's epigraph is Bruckner (dark-Romantic register, untracked
below by design). Part 1 therefore spends one Cage placement and one
public-domain allusion, and neither chapter carries both.

The pass for chapters 3–6 adds no row: Part 1's single Cage placement is
spent on chapter 2, and TONE.md §4.2 allows one per part. Chapters 3, 4,
and 5 carry no epigraph and no in-prose simile at all; chapter 6 carries
one dark-Romantic epigraph (Mahler's Ninth, public domain, untracked
here by design), which is Part 1's second and last placement in that
register. Chapters 7 and 8 inherit TONE.md §4.1's two worked placements
(the Mahler Sixth hammer at chapter 7's head, the Tristan simile in the
freeze section), so the chapter 7 pass should place one of them, not both.

The pass for chapter 7 adds no row. It places the Mahler Sixth hammer at the
chapter head — dark-Romantic, public domain, untracked here — and no
in-prose simile, so chapter 7 spends one reference placement in total.
Part 2's single Cage placement stays reserved for chapter 9 (row 3
above), which is where TONE.md §4.2's worked placement puts it; the
Tristan simile stays available to the chapter 8 pass's freeze section.

The pass for chapter 8 adds no row. It places the second of TONE.md §4.1's
two worked placements — the Tristan simile in the freeze section
(`book/ch08.md` §8.5) — and nothing else: no chapter epigraph, no
second simile. Chapter 8 therefore spends one reference placement in
total, as chapter 7 did, and the allocation this ledger anticipated
above (the hammer to chapter 7, Tristan to chapter 8) is now spent in
full. Part 2's single Cage placement stays reserved for chapter 9
(row 3), the only unspent placement left in this part.

The pass for chapter 9 spends row 3, the placement this ledger has held for
Part 2 since the chapters 1–2 pass: the title fragment "Come a little closer." at the
chapter head, attributed, with the payoff in the first sentence of
prose ("this chapter is about exactly how close we let it come" — the
chapter is about the C membrane). Chapter 9 carries no dark-Romantic
epigraph and no in-prose simile, so it spends one reference placement
in total, as chapters 7 and 8 did. Part 2 is now closed at three
placements — the Mahler Sixth hammer, the Tristan simile, and this one
— and no placement in this register is left unspent before Part 3,
whose reservation is row 1.

The pass for chapters 10–12 adds no row, and leaves row 1 unspent. It places
one reference in total, and it is the third of TONE.md §4.1's worked
placements: the Bruckner pause at chapter 10's head (`book/ch10.md`),
public domain, untracked here by design, with the two sentences of prose
§4.1 specifies tying the image to the scoped join. Chapters 11 and 12
carry no epigraph and no in-prose simile at all. Part 3's single Cage
placement stays reserved for the scheduler chapter (row 1, chapter 17),
which is where TONE.md §4.2's worked placement 1 puts it and which the chapters 14–17 pass
owns; the chapters 10–12 pass deliberately does not spend it, because a part has one and
chapter 17's material is what the quotation was chosen for.

The pass for chapters 14–17 adds no row and spends row 1, the placement
this ledger has held for Part 3 since the chapters 1–2 pass: the title fragment "Ain't
no rest for the wicked." at chapter 17's head, attributed, with the
payoff in the two sentences of prose immediately under it. TONE.md
§4.2's worked placement names the scheduler chapter and that is
chapter 17, whose subject — a deterministic scheduler that denies the
program any interleaving it did not ask for — is what the quotation
was chosen for. The prose adapts §4.2's wording in one respect: the
worked placement says "the deterministic scheduler in `--schedules`
mode", and the shipped flag is `--explore`, so the sentence names the
explorer. Chapters 14, 15 and 16 carry no epigraph and no in-prose
simile at all, so Part 3 closes at two reference placements in total —
the Bruckner pause at chapter 10's head (the chapters 10–12 pass, dark-Romantic,
untracked here) and this one — and **no placement in either register is
left unspent in Parts 1 through 3.**

The pass for chapters 18–21 adds no row and leaves Part 4's single Cage
placement unspent. It places one reference in total: a dark-Romantic
epigraph at chapter 18's head — Brahms and the twenty-one years his
First Symphony spent unfinished, public domain, untracked here by
design — which is also the Part 4 opener's position, since a part
opener is prose at the head of the part's first chapter (chapter 7 is
the model). The image carries one structural idea and no technical
load: the work is done before the downbeat, which is what compile-time
evaluation is. Chapter 18 carries no in-prose simile, so it spends one
reference placement in total, as chapters 7, 8 and 9 each did.
Chapters 19, 20 and 21 ship no prose at all (their gates have not
opened — `principles/TOC.md` §Deltas, the chapters 18–21 pass), so they spend nothing.
**Part 4's one Cage placement is deliberately left for the chapters 22–25 pass**, whose
chapter 24 — the no-build-scripts covenant, the supply-chain chapter —
is the material a placement in that register would be chosen for, and a
part has one. With chapter 2's row, chapter 9's, and chapter 17's
placed and Appendix C's planned, spending Part 4's on chapter 24 and
Part 5's per the paragraph below puts the book at six placements in
that register, which is the ceiling TONE.md §4.2 sets.

The pass for chapters 22–25 **spends Part 4's reserved placement**, which is
row 5 above, at chapter 24's head — the no-build-scripts covenant, which
is the material the chapters 18–21 pass's paragraph named as the reason to hold it. The
title fragment is "House of Glass.", attributed, epigraph position, and
the payoff is the first sentence of prose: a wolf package is one, because
everything it can do to the machine that builds it is written in a file
you can read. Delete the quotation and §24.1 still opens on three
incidents. Chapters 22 and 23 carry no epigraph and no in-prose simile at
all, and chapter 25 ships no prose (its gate has not opened —
`principles/TOC.md` §Deltas, the chapters 22–25 pass), so Part 4 closes at **two** reference
placements in total: the Brahms epigraph at chapter 18's head (the chapters 18–21 pass,
dark-Romantic, untracked here by design) and this one.

With chapter 2's row, chapter 9's, chapter 17's and now chapter 24's
placed, and Appendix C's planned, the book stands at **five** placements
in this register with **one** unspent — Part 5's, reserved for the solo
or the coda per the paragraph below. That is six, which is the ceiling
TONE.md §4.2 sets, so no future sprint may add a placement in this
register without retiring one.

The pass for Part 5 (chapters 26–28) adds no row and leaves the part's Cage
placement unspent. It spends **one** reference placement in total, and it
is dark-Romantic and therefore untracked below by design: Mahler's Ninth
at the head of chapter 28 (`book/ch28.md`), public domain, with the two
sentences of prose §4.1 requires tying the image to the section it
belongs to — §28.5, where a program's last act is to take everything
away. Chapters 26 and 27 carry no epigraph and no in-prose simile at all.
Part 5's opener is prose at the head of chapter 26 (chapter 7 is the
model) and carries no epigraph, deliberately: the part's opening page is
the honesty rule, and an allusion above it would be the first thing a
reader had to read past.

What is left unspent for the part's remaining four chapters, as the
sprint contract sets it: **one** dark-Romantic placement, whose intended
home is the coda (chapter 32) — the natural site of the book's final such
epigraph — and **one** Cage placement for the entire part, which is
therefore the last one in either register. The solo (chapter 31) is the
only other candidate for either; a future author should spend at most one
of them there and never both.

The Part 5 pass, second round (chapter 32, the coda) adds no row and spends the
dark-Romantic placement the paragraph above reserved for it: Tchaikovsky's
Sixth at the head of `book/ch32.md` — public domain, untracked below by
design — with the descent-to-the-floor image tied in the first sentence of
prose beneath it to the section it belongs to, §32.3, where the book's last
measurement puts an allocator underneath a closing brace. It is the book's
final placement in that register, and the chapter carries no in-prose
simile, so the coda spends one reference placement in total, as chapters 7,
8, 9, 18 and 28 each did.

**Part 5's single Cage placement is still unspent, and chapter 31 is the
only remaining candidate.** Chapters 29, 30 and 31 are held (their HOLD
notes and `principles/TOC.md` §Deltas carry the measured reasons), and a
placement in a chapter nobody can read is a ledger row without a page, so
this pass deliberately did not spend it. When the solo ships it may take
that one placement and no other — the coda has taken the dark-Romantic
half, and TONE.md §4.2's ceiling of six in that register is reached by
chapter 2's row, chapter 9's, chapter 17's, Appendix C's planned row,
Part 4's reserved-for-chapter-24 one, and this one. If the solo ships
without it, the register closes at five and the book is not poorer for it.

The dark-Romantic register (TONE.md §4.1 — Mahler, Bruckner, Wagner
allusions) is public domain and is deliberately *not* tracked here;
this ledger is for material with a rights holder.

`2ee7d8f` (chapters 30 and 31) spends row 6 and closes this register's budget
for Part 5. Chapter 30 carries no epigraph and no in-prose simile at all;
chapter 31 carries the Cage placement and nothing else. The part's two
dark-Romantic placements — Mahler's Ninth at chapter 28's head and
Tchaikovsky's Sixth at chapter 32's, both public domain and untracked here
by design — were already spent, so Part 5 ends at three reference
placements across seven chapters, which is the frequency TONE.md §4
describes rather than the ceiling it allows.

The alternative was to let the placement lapse. It was not taken, for a
stated reason: the reservation has been carried in this ledger since the Part 5 pass
and its only remaining candidate was the chapter that has now shipped, so
lapsing would have retired a budgeted allocation by inaction rather than
by decision. Row 2 (the diagnostics appendix) remains the one `planned`
row in this table, and it belongs to the back matter rather than to a part.

---

## 2. K&R attributions

Three of the projects part's builds are set beside the C programs they
descend from. The programs are folklore; **the listings in K&R are
copyrighted**, so the rule is absolute and has no exceptions:

- **No verbatim K&R code, ever.** Each C twin is an ORIGINAL
  implementation written *in the manner of* the named section — its own
  identifiers, its own comments, its own structure decisions.
- **Attributed twice:** in the chapter prose ("after K&R §x.y") and in
  the header comment of the vendored `.c` file, which also points back
  at this ledger.
- **Executed, not quoted:** every twin is compiled `-std=c99 -Wall
  -Werror` and run against declared cases by `cargo xtask contrast`
  (`samples/contrast/cases.toml`). A twin nobody runs is a paraphrase
  of a listing, which is the thing this section forbids.
- The book's side-by-side honesty rule applies to the comparison
  itself: line counts are measured with `wc`, and where wolf is not
  shorter the text says so.

Status values as in §1: `planned` (the twin is vendored and asserted,
its chapter not yet written) · `placed` (live in a chapter) ·
`cleared` (reviewed for the print edition) · `cut`.

| # | source | our twin | project | status | notes |
|---|--------|----------|---------|--------|-------|
| K1 | Kernighan & Ritchie, *The C Programming Language*, 2nd ed., §1.5–1.6 (character counting, the word-state machine) | `samples/contrast/count.c` | P1 `count` | placed | Original. The IN/OUT state machine and the `getc` loop are the teaching shape; identifiers, the per-file/total row structure, the `struct tally`, and the sentinel-int failure convention are ours. Compiled `-Werror`, four asserted cases (two files with a total, stdin with no total, one file, a file that will not open) |
| K2 | Kernighan & Ritchie, *The C Programming Language*, 2nd ed., §4.3 (the reverse-Polish calculator) | `samples/contrast/rpn.c` | P2 `rpn` | placed | Original. The getop/push/pop division of labor and the getch/ungetch pushback pair are the teaching shape; the `broken` error flag, the operator set, and the end-of-expression handling are ours. Compiled `-Werror`, four asserted cases (nested expression, division by zero, a pushed zero indistinguishable from an underflow, negative operands) |
| K3 | Kernighan & Ritchie, *The C Programming Language*, 2nd ed., §6.5 (the word-frequency binary tree) | `samples/contrast/wordtree.c` | P3 `wordtree` | placed | Original. The addtree/treeprint/talloc division of labor and the recursive in-order walk are the teaching shape; `dupstr` (not POSIX `strdup`), the `nomem` flag, the half-built-node cleanup, and `treefree` are ours. Compiled `-Werror`, three asserted cases (alphabetized walk with repeats, case folding, the empty tree) |

All three rows are `placed` as of the Part 5 pass's pin bump: chapters 26, 27 and
28 print their twins, and the printing is machine-checked in both
directions.

**This ledger stays at three rows, and the part stays at three
side-by-sides.** The Part 5 pass, second round tested whether P4 and P5 could carry twins
and the answer is no, for a reason that is the book's rig rather than a
judgment about C. A parallel grep in C is a pthreads program; `cargo xtask
contrast` compiles every twin with one hard-coded flag set (`-std=c99
-Wall -Werror`, no per-file flags) on ubuntu, macOS **and windows**, and
there is no pthreads on the third. Measured on linux/glibc, a pthreads
twin does compile and link under exactly those flags — which is the trap
worth recording, since it would pass locally and fail one lane of CI.
`<threads.h>` is C11 and absent on macOS; `fork`/`pipe` do not survive
strict `-std=c99` (`unknown type name 'pid_t'`). The coda (chapter 32) is
written *after* K&R §8.7 in the same sense the three twins are written
after their sections — the allocator is folklore and the shape is theirs —
but it carries **no C listing at all**, so there is nothing here to
attribute: no code of ours stands beside code of theirs. The prose credits
the section, which is the whole of what that chapter borrows. A future
author who wants a P5 twin needs a per-file flags channel in
`cases.toml` and a decision about the Windows lane, in that order, and a
new row here when the twin lands.

- Every ```` ```c ```` block in the book must appear **verbatim** in a
  vendored `.c` file, or `cargo xtask contrast` fails. Nine blocks
  currently match, and between them they cover all three twins whole:
  `count.c` in three slices, `rpn.c` in two, `wordtree.c` in four.
- Every printed *run* of a twin is a ```` ```c-run,from(<case name>)
  ```` block, and `cargo xtask contrast` derives the expected transcript
  from the named case in `cases.toml` — prompt from the file stem and
  argv, body from the asserted streams, exit status when it is nonzero —
  and compares byte for byte. Six such transcripts are checked.

So a twin cannot drift from its chapter, a chapter cannot misquote a
twin, and neither can print output the twin does not produce. The
attribution in prose ("after K&R §x.y") appears in the section that opens
each side-by-side, and the attribution in each `.c` header points back
here, which is the two-places rule this section requires.

The line-count claims those chapters make are also checked rather than
remembered: each carries a `<!-- WC (verify-docs): … -->` comment that
`cargo xtask verify-docs` recomputes, so the honesty rule's "line counts
come from `wc`" is a build failure when it stops being true.
