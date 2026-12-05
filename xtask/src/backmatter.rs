//! `cargo xtask backmatter [--check]` — the two back-matter pages that
//! are generated rather than written: Appendix A (the surface grammar,
//! from the pinned spec's `grammar.ebnf`) and the Solutions page (every
//! exercise's solution, from the corpus under `principles/`).
//!
//! The generated files live in the tree like any other page, so the web,
//! markdown, and PDF targets need no special case. `--check`
//! regenerates in memory and fails on drift, which is what CI runs; the
//! same call also compares the vendored spec artifacts against a sibling
//! wolf-lang checkout when one is present, and says so loudly when it is
//! not.

use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// One printed exercise: the chapter file that prints it and the section
/// heading it sits under (the bare chapter number for a chapter's batch
/// under `## Exercises`, wolf-book#84).
pub struct Printed {
    pub chapter: u32,
    pub section: String,
}

/// Chapters whose exercises the Solutions page publishes. Chapter 31 is
/// the one exception in the book (EXERCISES.md §4: the solo publishes
/// milestone checkpoints instead of answers) and chapter 32 sets none.
/// The range runs past both because chapters 33 and 34 arrived after them
/// and took the next free numbers rather than moving any (TOC.md
/// §Deltas, wolf-book#8, wolf-book#81); the `is_file` guard below is what skips 31 and
/// 32.
const SOLUTION_CHAPTERS: std::ops::RangeInclusive<u32> = 1..=34;

pub fn run(root: &Path, args: &[String]) -> Result<()> {
    let check = args.iter().any(|a| a == "--check");
    let pages = [
        ("book/back/appendix-a.md", appendix_a(root)?),
        ("book/back/solutions.md", solutions(root)?),
    ];
    let mut drift = Vec::new();
    for (rel, generated) in pages {
        let path = root.join(rel);
        let current = std::fs::read_to_string(&path).unwrap_or_default();
        if current == generated {
            println!("backmatter: {rel} up to date");
            continue;
        }
        if check {
            drift.push(rel.to_string());
        } else {
            std::fs::write(&path, &generated)
                .with_context(|| format!("writing {}", path.display()))?;
            println!("backmatter: wrote {rel}");
        }
    }
    spec_vendor_check(root)?;
    if !drift.is_empty() {
        bail!(
            "backmatter: {} is generated and has drifted — run `cargo xtask backmatter`",
            drift.join(", ")
        );
    }
    Ok(())
}

/// Appendix A: the surface grammar, verbatim from the vendored EBNF.
fn appendix_a(root: &Path) -> Result<String> {
    let ebnf = read_vendored(root, "grammar.ebnf")?;
    let body: String = ebnf
        .lines()
        .skip_while(|l| l.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let mut out = String::from(
        "# Appendix A — Grammar summary\n\
         \n\
         The whole surface grammar of wolf, in one place. It is not written\n\
         here: it is extracted from the specification's grammar document and\n\
         copied into this book by CI, so a production on this page and a\n\
         production the parser implements cannot disagree. Where this appendix\n\
         and a chapter differ about what parses, this appendix is right and the\n\
         chapter has a bug.\n\
         \n\
         Terminals are quoted. `IDENT`, `INT`, `FLOAT`, `STRING` and the\n\
         character classes they are built from come first; the item, type,\n\
         statement and expression grammars follow. `TERM` is a statement\n\
         terminator: a newline, or a semicolon where one line holds two\n\
         statements.\n\
         \n\
         ```ebnf\n",
    );
    out.push_str(body.trim_end());
    out.push_str("\n```\n");
    Ok(out)
}

/// Every exercise the chapters actually print, with the section it ends.
/// An exercise held out of a chapter has no reader-facing stem, so the
/// Solutions page does not publish an answer to a question the reader
/// was never asked.
pub fn printed_exercises(root: &Path) -> Result<BTreeMap<(u32, u32), Printed>> {
    let mut found = BTreeMap::new();
    for ch in SOLUTION_CHAPTERS {
        let path = root.join(format!("book/ch{ch:02}.md"));
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let text = crate::render::strip_html_comments(&text);
        let mut section = format!("{ch}.0");
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("## ") {
                if let Some(num) = rest.split_whitespace().next() {
                    if num.starts_with(char::is_numeric) {
                        section = num.to_string();
                    }
                }
                // A batch of exercises at a chapter's end (`## Exercises`,
                // chapters 33 and 34) is set by the chapter as a whole, not
                // by the numbered section above it (wolf-book#84): it links
                // the chapter's own anchor. Any other unnumbered heading (a
                // chapter's closing pages) keeps the section before it.
                if rest.trim() == "Exercises" {
                    section = ch.to_string();
                }
            }
            if let Some(key) = exercise_marker(line) {
                found.insert(
                    key,
                    Printed {
                        chapter: ch,
                        section: section.clone(),
                    },
                );
            }
        }
    }
    Ok(found)
}

/// The Solutions page: one collapsed block per printed exercise, in
/// chapter and then numeric order, assembled from the two places
/// solutions live.
fn solutions(root: &Path) -> Result<String> {
    let printed = printed_exercises(root)?;
    let mut blocks: BTreeMap<(u32, u32), String> = BTreeMap::new();
    let exemplar = root.join("principles/EXERCISES.md");
    harvest(&exemplar, &mut blocks)?;
    for ch in SOLUTION_CHAPTERS {
        let path = root.join(format!("principles/exercises/ch{ch:02}/EXERCISES.md"));
        if path.is_file() {
            harvest(&path, &mut blocks)?;
        }
    }
    let mut out = String::from(
        "# Solutions\n\
         \n\
         Every exercise in chapters 1 through 30 has a solution here, and\n\
         every solution program is a sample like any other: extracted,\n\
         executed, and snapshot-checked in the same CI run as the chapters. A\n\
         solution that stops compiling fails the book's build. Outputs are\n\
         pasted from those runs.\n\
         \n\
         Solutions are collapsed. Open one when you have written yours, or\n\
         when you are stuck in the specific way that a hint cannot reach.\n\
         Reading a solution before attempting the exercise costs you the\n\
         exercise; the book has no way to stop you and no interest in trying.\n\
         \n\
         The solo project publishes six checkpoints inside its own chapter\n\
         instead of answers, and it is the only page in the book that\n\
         withholds one. The coda sets no exercises.\n",
    );
    let mut current_chapter = 0;
    let mut published = 0usize;
    for ((ch, num), body) in &blocks {
        let Some(where_printed) = printed.get(&(*ch, *num)) else {
            continue;
        };
        if *ch != current_chapter {
            current_chapter = *ch;
            out.push_str(&format!("\n## Chapter {ch}\n"));
        }
        // The backlink to the section that set the exercise, written as
        // raw HTML rather than markdown (wolf-book#3). The `<summary>`
        // line is inside a raw-HTML block, so a markdown parser leaves
        // its contents alone: `[§3.4](../ch03.md#3.4)` reached the web
        // edition as punctuation, on all 280 of them. An `<a>` is what
        // the block's own grammar can carry — mdBook rewrites the `.md`
        // to `.html` in an href it did not itself build, so the target
        // is still written the way every other link in this repository
        // is — and the print edition turns the same element into a
        // typst cross-reference to the section's label
        // (`render::typst_inline`), which is the half the site lane
        // declined to guess at.
        // A section is `§N.M`; a chapter's batch (`section` is the bare
        // chapter number, wolf-book#84) is `Chapter N`, at the chapter
        // heading's anchor, whose typst label `sec-N` exists too.
        let label = if where_printed.section.contains('.') {
            format!("§{}", where_printed.section)
        } else {
            format!("Chapter {}", where_printed.section)
        };
        let link = format!(
            "<a href=\"../ch{:02}.md#{}\">{label}</a>",
            where_printed.chapter, where_printed.section
        );
        out.push_str(&format!(
            "\n<details>\n<summary>Exercise {ch}-{num}. {link}</summary>\n\n{}\n</details>\n",
            body.trim_end()
        ));
        published += 1;
    }
    println!(
        "backmatter: {published} solution(s) published, {} on file",
        blocks.len()
    );
    if blocks.is_empty() {
        bail!("backmatter: no solutions found under principles/ — the corpus moved");
    }
    Ok(out)
}

/// Pull `**Exercise N-M** …` blocks out of one solutions document. A
/// block runs to the next exercise marker or the next `##` heading,
/// whichever comes first; the section headings themselves are repo
/// structure and stay out of the reader's page.
fn harvest(path: &Path, into: &mut BTreeMap<(u32, u32), String>) -> Result<()> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let mut key: Option<(u32, u32)> = None;
    let mut buf = String::new();
    let mut in_fence = false;
    let flush = |key: &mut Option<(u32, u32)>,
                 buf: &mut String,
                 into: &mut BTreeMap<(u32, u32), String>| {
        if let Some(k) = key.take() {
            let body = buf.trim().to_string();
            if !body.is_empty() {
                into.insert(k, body);
            }
        }
        buf.clear();
    };
    for line in text.lines() {
        if line.starts_with("```") {
            in_fence = !in_fence;
        }
        if !in_fence {
            if let Some(k) = exercise_marker(line) {
                flush(&mut key, &mut buf, into);
                key = Some(k);
            } else if line.starts_with("## ") {
                flush(&mut key, &mut buf, into);
                continue;
            } else if line.starts_with("### ") {
                // Deeper headings are the same repo structure `## `
                // already keeps off the reader's page; skip them
                // without ending the block.
                continue;
            }
        }
        if key.is_some() {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    flush(&mut key, &mut buf, into);
    Ok(())
}

/// `**Exercise 12-3**` → `(12, 3)`. Appendix exercises (`B-1`, `C-2`)
/// are not chapter exercises and are not published here.
fn exercise_marker(line: &str) -> Option<(u32, u32)> {
    let rest = line.trim_start().strip_prefix("**Exercise ")?;
    let id = rest.split("**").next()?;
    let (ch, num) = id.split_once('-')?;
    Some((ch.trim().parse().ok()?, num.trim().parse().ok()?))
}

fn read_vendored(root: &Path, name: &str) -> Result<String> {
    let path = root.join("vendor/spec").join(name);
    std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))
}

/// The vendored spec artifacts against a sibling wolf-lang checkout.
/// Absent sibling is a loud SKIP, never a silent pass (house rule).
fn spec_vendor_check(root: &Path) -> Result<()> {
    let sibling = match sibling_spec(root) {
        Some(dir) => dir,
        None => {
            println!(
                "backmatter: SKIP spec drift check — no wolf-lang checkout beside this repo \
                 (set WOLF_LANG_PATH); the vendored copies under vendor/spec/ are what \
                 Appendix A and the clause checks read"
            );
            return Ok(());
        }
    };
    let mut drift = Vec::new();
    for name in ["grammar.ebnf", "anchors.json"] {
        let theirs = std::fs::read_to_string(sibling.join(name))
            .with_context(|| format!("reading {}", sibling.join(name).display()))?;
        if read_vendored(root, name)? != theirs {
            drift.push(name);
        }
    }
    // The third vendored artifact, and the one this check did not look
    // at for the whole 0.2 line (wolf-book#7). It is not copied from
    // `spec/`: upstream has no `diagnostic-codes.txt` at all. It is
    // DERIVED from `docs/diagnostics.md`, so the drift check derives it
    // the same way rather than diffing a file that does not exist
    // there. A stale catalog used to pass green in both directions,
    // because `verify_diagnostic_codes` only ever asked whether the
    // codes the book SHOWS are members of it.
    let upstream_docs = sibling
        .parent()
        .map(|p| p.join("docs/diagnostics.md"))
        .filter(|p| p.is_file());
    match upstream_docs {
        None => println!(
            "backmatter: SKIP diagnostic catalog drift check — the sibling wolf-lang \
             checkout has no docs/diagnostics.md; vendor/spec/diagnostic-codes.txt is \
             what Appendix C is checked against"
        ),
        Some(path) => {
            let doc = std::fs::read_to_string(&path)
                .with_context(|| format!("reading {}", path.display()))?;
            if let Some(detail) = catalog_drift(&read_vendored(root, "diagnostic-codes.txt")?, &doc)
            {
                // Named before the bail: WHICH code moved is the whole
                // content of the finding, and the summary line below
                // has room only for the file.
                eprintln!("backmatter: vendor/spec/diagnostic-codes.txt — {detail}");
                drift.push("diagnostic-codes.txt");
            }
        }
    }
    if drift.is_empty() {
        println!("backmatter: vendored spec artifacts match the sibling wolf-lang checkout");
        Ok(())
    } else {
        bail!(
            "backmatter: vendor/spec/{} differs from the sibling wolf-lang checkout — \
             re-vendor deliberately, at a pin bump",
            drift.join(", vendor/spec/")
        )
    }
}

/// The catalog as `docs/diagnostics.md` publishes it: the code of every
/// `## E####` / `## W####` heading, in the order the document carries
/// them. This is the derivation `vendor/spec/diagnostic-codes.txt` IS,
/// written down once so the gate and a re-vendor cannot disagree.
pub fn derive_diagnostic_codes(diagnostics_md: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in diagnostics_md.lines() {
        let Some(rest) = line.strip_prefix("## ") else {
            continue;
        };
        let code: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        let mut chars = code.chars();
        let is_code = matches!(chars.next(), Some('E') | Some('W'))
            && code.len() == 5
            && chars.all(|c| c.is_ascii_digit());
        if is_code {
            out.push(code);
        }
    }
    out
}

/// The comparison itself, with no filesystem in it, so the defect this
/// gate exists for can be planted in a test rather than described in a
/// comment. Both directions, and the message names the codes: WHICH
/// code moved is the whole content of the finding.
fn catalog_drift(vendored: &str, diagnostics_md: &str) -> Option<String> {
    let theirs = derive_diagnostic_codes(diagnostics_md);
    let ours: Vec<String> = vendored
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    if ours == theirs {
        return None;
    }
    let missing: Vec<&String> = theirs.iter().filter(|c| !ours.contains(c)).collect();
    let extra: Vec<&String> = ours.iter().filter(|c| !theirs.contains(c)).collect();
    let mut parts = Vec::new();
    if !missing.is_empty() {
        parts.push(format!(
            "the compiler has {} the vendored copy does not list",
            joined_codes(&missing)
        ));
    }
    if !extra.is_empty() {
        parts.push(format!(
            "the vendored copy lists {} the compiler no longer has",
            joined_codes(&extra)
        ));
    }
    if parts.is_empty() {
        parts.push(format!(
            "the same {} codes in a different order",
            theirs.len()
        ));
    }
    Some(parts.join("; "))
}

fn joined_codes(codes: &[&String]) -> String {
    codes
        .iter()
        .map(|c| format!("`{c}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn sibling_spec(root: &Path) -> Option<PathBuf> {
    let candidates = [
        std::env::var_os("WOLF_LANG_PATH").map(PathBuf::from),
        root.parent().map(|p| p.join("wolf-lang")),
    ];
    candidates
        .into_iter()
        .flatten()
        .map(|p| p.join("spec"))
        .find(|p| p.join("grammar.ebnf").is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "# Diagnostics

## E0001 — a thing

Prose.

## E0005 — a retired thing

Prose, and a `## ` that is not a heading in a fence would live here.

## W0603 — a lint

Prose.
";

    #[test]
    fn derives_the_codes_in_document_order() {
        assert_eq!(derive_diagnostic_codes(DOC), ["E0001", "E0005", "W0603"]);
    }

    #[test]
    fn a_heading_that_is_not_a_code_is_not_a_code() {
        let doc = "## Diagnostics\n## E12 — too short\n## EXXXX — not digits\n";
        assert!(derive_diagnostic_codes(doc).is_empty());
    }

    #[test]
    fn an_unmoved_catalog_does_not_drift() {
        assert_eq!(catalog_drift("E0001\nE0005\nW0603\n", DOC), None);
    }

    // The planted defect this gate exists for, in the direction that
    // actually happened: a code RETIRES upstream and the vendored copy
    // still lists it. Green for the whole 0.2 line before wolf-book#7.
    #[test]
    fn a_stale_catalog_naming_a_retired_code_drifts() {
        let doc = DOC.replace("## E0005 — a retired thing\n\nProse, and a `## ` that is not a heading in a fence would live here.\n\n", "");
        let msg = catalog_drift("E0001\nE0005\nW0603\n", &doc).expect("stale catalog must drift");
        assert!(msg.contains("`E0005`"), "{msg}");
        assert!(msg.contains("no longer has"), "{msg}");
    }

    // And the other direction: the compiler grows a code and the
    // vendored copy has not been re-derived.
    #[test]
    fn a_catalog_missing_a_new_code_drifts() {
        let msg = catalog_drift("E0001\nW0603\n", DOC).expect("missing code must drift");
        assert!(msg.contains("`E0005`"), "{msg}");
        assert!(msg.contains("does not list"), "{msg}");
    }

    #[test]
    fn a_reordered_catalog_drifts_too() {
        let msg = catalog_drift("E0005\nE0001\nW0603\n", DOC).expect("reorder must drift");
        assert!(msg.contains("different order"), "{msg}");
    }

    // wolf-book#84: a chapter that ends with a batch of exercises under
    // an unnumbered `## Exercises` heading sets them for the chapter, not
    // for the last numbered section above the heading (34-5 … 34-7 linked
    // §34.5, and 33-5 … 33-7 §33.4). An exercise inside a numbered
    // section, and one under any other unnumbered heading (a chapter's
    // closing pages, `The shelf, and what it cannot do`), keeps the
    // section before it.
    #[test]
    fn a_batch_of_exercises_belongs_to_its_chapter() {
        let root = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir_all(root.path().join("book")).unwrap();
        std::fs::write(
            root.path().join("book/ch05.md"),
            "# 5. A chapter\n\n## 5.1 The first section\n\n**Exercise 5-1** *(fingers)*. One.\n\n\
             ## 5.2 The second section\n\n**Exercise 5-2** *(fingers)*. Two.\n\n\
             ## The shelf, and what it cannot do\n\n**Exercise 5-3** *(design)*. Three.\n\n\
             ## Exercises\n\n**Exercise 5-4** *(design)*. Four.\n\n**Exercise 5-5** *(design)*. Five.\n",
        )
        .unwrap();
        let found = printed_exercises(root.path()).unwrap();
        let section = |n: u32| found.get(&(5, n)).map(|p| p.section.clone());
        assert_eq!(section(1).as_deref(), Some("5.1"));
        assert_eq!(section(2).as_deref(), Some("5.2"));
        assert_eq!(section(3).as_deref(), Some("5.2"), "a closing page");
        assert_eq!(section(4).as_deref(), Some("5"), "the batch's first");
        assert_eq!(section(5).as_deref(), Some("5"), "the batch's last");
    }
}
