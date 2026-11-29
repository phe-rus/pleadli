//! Whether a draft is ready to be issued.
//!
//! A draft may hold blanks (`....`), the way a clerk's form does. Issuing it
//! seals it, signs it and numbers it, so a paper whose whole purpose depends on
//! a few particulars cannot be issued without them. Only those particulars are
//! enforced; every other blank is shown to the officer and left to them.
//!
//! Essential, by paper:
//! - Charge sheet and indictment (Magistrates Courts Act; Trial on Indictments
//!   Act, s. 24): the accused named, and for every count the statement of the
//!   offence with the provision it is laid under, and the particulars.
//! - Directions to Police: at least one real instruction.
//! - Written reasons for declining to charge: the reasons.

use serde::Serialize;

use super::document_content::{Block, DocumentContent};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Gap {
    /// `accused`, `no_counts`, `statement`, `provision`, `particulars`, `instruction`, `reasons` or `blanks`.
    pub code: String,
    /// Which count it concerns, from 1, or none.
    pub count: Option<usize>,
    /// A missing essential stops issue; blanks left elsewhere only inform.
    pub essential: bool,
    /// How many blanks, for `blanks`.
    pub blanks: Option<usize>,
}

fn gap(code: &str, count: Option<usize>) -> Gap {
    Gap {
        code: code.into(),
        count,
        essential: true,
        blanks: None,
    }
}

/// A run of four or more dots is a blank left for the officer.
fn blanks_in(text: &str) -> usize {
    let mut n = 0;
    let mut run = 0;
    for c in text.chars() {
        if c == '.' {
            run += 1;
            if run == 4 {
                n += 1;
            }
        } else {
            run = 0;
        }
    }
    n
}

/// Real words: something other than dots, dashes and spaces.
fn is_empty(text: &str) -> bool {
    !text.chars().any(|c| c.is_alphanumeric())
}

fn block_texts(b: &Block) -> Vec<String> {
    match b {
        Block::Heading { text } | Block::Paragraph { text } | Block::Note { text } => {
            vec![text.clone()]
        }
        Block::Fields { rows } => rows
            .iter()
            .flat_map(|r| [r.label.clone(), r.value.clone()])
            .collect(),
        Block::List { items, .. } => items.iter().map(|i| i.text.clone()).collect(),
        Block::Signature { .. } => Vec::new(),
    }
}

fn mentions_provision(statement: &str) -> bool {
    let s = statement.to_lowercase();
    s.contains("contrary to")
        || s.contains("section")
        || s.contains("c/s")
        || s.contains(" s. ")
        || s.contains("article")
        || s.contains("art.")
}

pub fn check(kind: &str, content: &DocumentContent) -> Vec<Gap> {
    let mut gaps = Vec::new();
    let blocks = &content.blocks;
    match kind {
        "charge_sheet" | "indictment" => {
            // The accused: after "versus" on the heading, or in the list that follows it.
            let mut accused_ok = false;
            for (i, b) in blocks.iter().enumerate() {
                if let Block::Heading { text } = b {
                    let lower = text.to_lowercase();
                    if let Some(at) = lower.find("versus") {
                        let rest = &text[at + "versus".len()..];
                        if !is_empty(rest) {
                            accused_ok = true;
                        } else if let Some(Block::List { items, .. }) = blocks.get(i + 1) {
                            accused_ok =
                                !items.is_empty() && items.iter().all(|it| !is_empty(&it.text));
                        }
                        break;
                    }
                }
            }
            let has_versus = blocks.iter().any(
                |b| matches!(b, Block::Heading { text } if text.to_lowercase().contains("versus")),
            );
            if has_versus && !accused_ok {
                gaps.push(gap("accused", None));
            }
            let mut count = 0usize;
            for b in blocks {
                match b {
                    Block::Fields { rows } => {
                        for r in rows.iter().filter(|r| {
                            r.label == "Statement of offence" || r.label == "Chef d'accusation"
                        }) {
                            count += 1;
                            if is_empty(&r.value) {
                                gaps.push(gap("statement", Some(count)));
                            } else if !mentions_provision(&r.value) {
                                gaps.push(gap("provision", Some(count)));
                            }
                        }
                    }
                    Block::Paragraph { text }
                        if text.starts_with("Particulars of offence:")
                            && is_empty(&text["Particulars of offence:".len()..]) =>
                    {
                        gaps.push(gap("particulars", Some(count.max(1))));
                    }
                    _ => {}
                }
            }
            // The office's own builder words a charge sheet from the record: an "Accused" row,
            // a "Count n: Statement of Offence" heading, and a particulars heading only when particulars exist.
            let mut n = 0usize;
            for (i, b) in blocks.iter().enumerate() {
                match b {
                    Block::Fields { rows } => {
                        if let Some(r) = rows.iter().find(|r| r.label == "Accused") {
                            if is_empty(&r.value) {
                                gaps.push(gap("accused", None));
                            }
                        }
                    }
                    Block::Heading { text }
                        if text.to_lowercase().contains(": statement of offence") =>
                    {
                        n += 1;
                        count += 1;
                        match blocks.get(i + 1) {
                            Some(Block::Paragraph { text }) if !is_empty(text) => {
                                if !mentions_provision(text) {
                                    gaps.push(gap("provision", Some(n)));
                                }
                            }
                            _ => gaps.push(gap("statement", Some(n))),
                        }
                        let rest = blocks[i + 1..].iter().take_while(|b| !matches!(b, Block::Signature { .. }) && !matches!(b, Block::Heading { text } if text.to_lowercase().contains(": statement of offence")));
                        if !rest.into_iter().any(|b| matches!(b, Block::Heading { text } if text == "Particulars of Offence")) {
                            gaps.push(gap("particulars", Some(n)));
                        }
                    }
                    _ => {}
                }
            }
            if count == 0 {
                gaps.push(gap("no_counts", None));
            }
        }
        "directions_to_police" => {
            let any = blocks.iter().any(|b| matches!(b, Block::List { items, .. } if items.iter().any(|i| !is_empty(&i.text))));
            if !any {
                gaps.push(gap("instruction", None));
            }
        }
        "decline_reasons" => {
            let any = blocks.iter().any(|b| matches!(b, Block::Paragraph { text } if text.split_whitespace().count() > 12 && blanks_in(text) == 0));
            if !any {
                gaps.push(gap("reasons", None));
            }
        }
        _ => {}
    }
    let blanks: usize = blocks
        .iter()
        .flat_map(block_texts)
        .map(|t| blanks_in(&t))
        .sum();
    // Blanks that were already reported as essential are not counted twice.
    let reported = gaps.len();
    if blanks > reported {
        gaps.push(Gap {
            code: "blanks".into(),
            count: None,
            essential: false,
            blanks: Some(blanks - reported),
        });
    }
    gaps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::document_content::{Field, ListItem};

    fn doc(blocks: Vec<Block>) -> DocumentContent {
        DocumentContent {
            blocks,
            ..Default::default()
        }
    }
    fn sheet(accused: &str, statement: &str, particulars: &str) -> DocumentContent {
        doc(vec![
            Block::Heading {
                text: "Uganda versus".into(),
            },
            Block::List {
                ordered: true,
                items: vec![ListItem {
                    title: None,
                    text: accused.into(),
                }],
            },
            Block::Heading {
                text: "Count I".into(),
            },
            Block::Fields {
                rows: vec![Field {
                    label: "Statement of offence".into(),
                    value: statement.into(),
                }],
            },
            Block::Paragraph {
                text: format!("Particulars of offence: {particulars}"),
            },
        ])
    }

    #[test]
    fn a_charge_sheet_with_blank_accused_and_particulars_is_not_ready() {
        let g = check(
            "charge_sheet",
            &sheet(
                "....................",
                "Theft, contrary to section 254 of the Penal Code Act",
                "....................",
            ),
        );
        let codes: Vec<_> = g
            .iter()
            .filter(|g| g.essential)
            .map(|g| g.code.as_str())
            .collect();
        assert_eq!(codes, vec!["accused", "particulars"]);
    }

    #[test]
    fn a_complete_charge_sheet_is_ready_even_with_a_blank_court_case_number() {
        let mut c = sheet(
            "OKELLO JAMES",
            "Theft, contrary to section 254(1) of the Penal Code Act",
            "OKELLO JAMES, on 2 May 2026 at Kampala, stole a phone.",
        );
        c.blocks.insert(
            0,
            Block::Paragraph {
                text: "IN THE CHIEF MAGISTRATE'S COURT AT ....................".into(),
            },
        );
        let g = check("charge_sheet", &c);
        assert!(g.iter().all(|g| !g.essential), "{g:?}");
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].code, "blanks");
    }

    #[test]
    fn a_statement_without_a_provision_is_not_ready() {
        let g = check(
            "charge_sheet",
            &sheet("OKELLO JAMES", "Theft", "stole a phone"),
        );
        assert_eq!(
            g.iter().map(|g| g.code.as_str()).collect::<Vec<_>>(),
            vec!["provision"]
        );
    }

    #[test]
    fn an_indictment_names_the_accused_in_its_heading() {
        let c = doc(vec![
            Block::Heading {
                text: "Uganda versus OKELLO JAMES".into(),
            },
            Block::Fields {
                rows: vec![Field {
                    label: "Statement of offence".into(),
                    value: "Murder, contrary to sections 188 and 189 of the Penal Code Act".into(),
                }],
            },
            Block::Paragraph {
                text: "Particulars of offence: OKELLO JAMES murdered AKELLO MARY.".into(),
            },
        ]);
        assert!(check("indictment", &c).is_empty());
    }

    #[test]
    fn other_papers_only_report_their_blanks() {
        let g = check(
            "letter",
            &doc(vec![Block::Paragraph {
                text: "Dear ...., see ....".into(),
            }]),
        );
        assert_eq!(g.len(), 1);
        assert!(!g[0].essential);
        assert_eq!(g[0].blanks, Some(2));
    }
}
