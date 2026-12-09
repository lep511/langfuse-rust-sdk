//! A research ledger the agent fills in while it works.
//!
//! The ledger is a set of custom tools (`#[tools]` on a stateful struct, as in the Strands Harness
//! SDK) that give the research process an explicit structure: the sub-question plan, every source
//! with its kind (primary or secondary), every extracted claim with its quote and citation, and every
//! claim that could not be backed by a strong source. `review_ledger` hands the whole record back to
//! the agent for the citation check before it sends the report, and the CLI saves it as JSON.

use std::path::PathBuf;
use std::sync::Mutex;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strands::tools;

/// How authoritative a source is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// Official documentation, specifications, standards, original datasets, legislation, or the
    /// author's own publication.
    Primary,
    /// Peer-reviewed papers and academic publications.
    PeerReviewed,
    /// Blog posts, news articles, summaries, forums and other second-hand reports.
    Secondary,
    /// A document or data file attached to the session by the user.
    Attached,
}

#[derive(Debug, Clone, Serialize)]
pub struct Source {
    pub id: String,
    pub location: String,
    pub title: String,
    pub kind: SourceKind,
    pub read_in_full: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_for: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Evidence {
    pub sub_question: usize,
    pub source_id: String,
    pub claim: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Flag {
    pub claim: String,
    pub reason: String,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct LedgerState {
    pub attached_documents: Vec<String>,
    pub sub_questions: Vec<String>,
    pub sources: Vec<Source>,
    pub evidence: Vec<Evidence>,
    pub flags: Vec<Flag>,
}

/// The ledger shared between the tools and the CLI.
pub struct ResearchLedger {
    state: Mutex<LedgerState>,
}

impl ResearchLedger {
    pub fn new(attached_documents: Vec<PathBuf>) -> Self {
        let attached_documents = attached_documents
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        Self {
            state: Mutex::new(LedgerState {
                attached_documents,
                ..Default::default()
            }),
        }
    }

    /// A copy of everything recorded so far.
    pub fn snapshot(&self) -> LedgerState {
        self.state.lock().expect("ledger lock").clone()
    }
}

#[tools]
impl ResearchLedger {
    /// List the documents and data files the user attached to this research session. Read each one
    /// in full with the `read` tool; they count as sources with kind "attached".
    #[tool]
    pub async fn list_attached_documents(&self) -> Result<String, String> {
        let state = self.state.lock().map_err(|e| e.to_string())?;
        if state.attached_documents.is_empty() {
            return Ok("No documents were attached to this session.".into());
        }
        Ok(state
            .attached_documents
            .iter()
            .map(|d| format!("- {d}"))
            .collect::<Vec<_>>()
            .join("\n"))
    }

    /// Register the 3 to 5 concrete sub-questions that, answered together, cover the topic. Call this
    /// once before gathering evidence; calling it again replaces the plan. Returns the numbered plan.
    #[tool]
    pub async fn register_sub_questions(
        &self,
        /// The sub-questions, in the order the report will answer them (3 to 5 items).
        questions: Vec<String>,
    ) -> Result<String, String> {
        let questions: Vec<String> = questions
            .into_iter()
            .map(|q| q.trim().to_string())
            .filter(|q| !q.is_empty())
            .collect();
        if !(3..=5).contains(&questions.len()) {
            return Err(format!(
                "expected 3 to 5 sub-questions, got {}",
                questions.len()
            ));
        }
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        state.sub_questions = questions;
        Ok(state
            .sub_questions
            .iter()
            .enumerate()
            .map(|(i, q)| format!("Q{}: {q}", i + 1))
            .collect::<Vec<_>>()
            .join("\n"))
    }

    /// Record a source you have read. Returns its citation id (such as "S3") to use in the report.
    /// Recording the same location again updates it and keeps its id.
    #[tool]
    pub async fn record_source(
        &self,
        /// The URL, or the file path for an attached document.
        location: String,
        /// The title of the page, paper or document.
        title: String,
        /// How authoritative the source is: primary, peer_reviewed, secondary or attached.
        kind: SourceKind,
        /// True only if you read the whole source, not just a search snippet or a summary.
        read_in_full: bool,
        /// When this primary source replaces a secondary one you cited before, that source's id.
        primary_for: Option<String>,
    ) -> Result<String, String> {
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        if let Some(existing) = state.sources.iter_mut().find(|s| s.location == location) {
            existing.title = title;
            existing.kind = kind;
            existing.read_in_full |= read_in_full;
            existing.primary_for = primary_for.or(existing.primary_for.take());
            return Ok(format!("{} updated", existing.id));
        }
        let id = format!("S{}", state.sources.len() + 1);
        state.sources.push(Source {
            id: id.clone(),
            location,
            title,
            kind,
            read_in_full,
            primary_for,
        });
        Ok(id)
    }

    /// Record one specific claim, data point or quote extracted from a recorded source, attached to the
    /// sub-question it helps answer.
    #[tool]
    pub async fn record_evidence(
        &self,
        /// The sub-question number, 1-based, as returned by register_sub_questions.
        sub_question: usize,
        /// The citation id of the source, such as "S2".
        source_id: String,
        /// The claim or data point, in your words.
        claim: String,
        /// A direct quote from the source supporting the claim, if there is one.
        quote: Option<String>,
    ) -> Result<String, String> {
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        if sub_question == 0 || sub_question > state.sub_questions.len() {
            return Err(format!(
                "sub_question must be between 1 and {}; register the sub-questions first",
                state.sub_questions.len()
            ));
        }
        if !state.sources.iter().any(|s| s.id == source_id) {
            return Err(format!(
                "unknown source id {source_id}; record the source first"
            ));
        }
        state.evidence.push(Evidence {
            sub_question,
            source_id,
            claim,
            quote,
        });
        Ok(format!(
            "evidence #{} recorded for Q{sub_question}",
            state.evidence.len()
        ))
    }

    /// Flag a claim in the report that no primary or peer-reviewed source could back, or that comes
    /// from your own knowledge rather than a source.
    #[tool]
    pub async fn flag_claim(
        &self,
        /// The claim being flagged.
        claim: String,
        /// Why it is flagged, such as "only a secondary source was available" or "from model knowledge".
        reason: String,
    ) -> Result<String, String> {
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        state.flags.push(Flag { claim, reason });
        Ok(format!("flag #{} recorded", state.flags.len()))
    }

    /// Review the whole ledger before sending the report: the plan, every source with its kind, the
    /// evidence per sub-question, sub-questions and sources with no evidence recorded, secondary
    /// citations without a primary replacement, sources not read in full, and flagged claims.
    #[tool]
    pub async fn review_ledger(&self) -> Result<String, String> {
        let state = self.state.lock().map_err(|e| e.to_string())?;
        Ok(render_review(&state))
    }
}

fn render_review(state: &LedgerState) -> String {
    let mut out = String::new();
    out.push_str("## Sub-questions\n");
    for (i, q) in state.sub_questions.iter().enumerate() {
        let n = state
            .evidence
            .iter()
            .filter(|e| e.sub_question == i + 1)
            .count();
        out.push_str(&format!("Q{}: {q} ({n} evidence items)\n", i + 1));
    }
    out.push_str("\n## Sources\n");
    for s in &state.sources {
        out.push_str(&format!(
            "{} [{:?}{}] {} <{}>{}\n",
            s.id,
            s.kind,
            if s.read_in_full {
                ""
            } else {
                ", NOT read in full"
            },
            s.title,
            s.location,
            s.primary_for
                .as_deref()
                .map(|p| format!(" (primary for {p})"))
                .unwrap_or_default(),
        ));
    }
    out.push_str("\n## Evidence\n");
    for e in &state.evidence {
        out.push_str(&format!(
            "Q{} [{}] {}",
            e.sub_question, e.source_id, e.claim
        ));
        if let Some(q) = &e.quote {
            out.push_str(&format!(" — \"{q}\""));
        }
        out.push('\n');
    }

    let mut problems = Vec::new();
    for (i, q) in state.sub_questions.iter().enumerate() {
        if !state.evidence.iter().any(|e| e.sub_question == i + 1) {
            // With sources recorded, an empty sub-question means the extracted claims were never
            // recorded, not that the sources don't cover it: asking for the report to say so
            // instead would understate what was actually read.
            let next = if state.sources.is_empty() {
                "no source is recorded for it: gather sources, or say the sources don't cover it"
            } else {
                "call record_evidence for each claim you take from a source for it, \
                 or say the sources don't cover it"
            };
            problems.push(format!("Q{} has no evidence, {next}: {q}", i + 1));
        }
    }
    for s in &state.sources {
        if !state.evidence.iter().any(|e| e.source_id == s.id) {
            problems.push(format!(
                "{} has no evidence recorded: call record_evidence for what you used from it, or don't cite it",
                s.id
            ));
        }
        let replaced = state
            .sources
            .iter()
            .any(|p| p.primary_for.as_deref() == Some(s.id.as_str()));
        if s.kind == SourceKind::Secondary && !replaced {
            problems.push(format!(
                "{} is secondary with no primary replacement: look for the primary source, else flag the claims citing it",
                s.id
            ));
        }
        if !s.read_in_full {
            problems.push(format!("{} was not read in full", s.id));
        }
    }
    out.push_str("\n## Citation check\n");
    if problems.is_empty() {
        out.push_str("No open problems.\n");
    } else {
        for p in problems {
            out.push_str(&format!("- {p}\n"));
        }
    }
    out.push_str("\n## Flagged claims\n");
    for f in &state.flags {
        out.push_str(&format!("- {} ({})\n", f.claim, f.reason));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn review_reports_gaps_and_secondary_sources() {
        let ledger = ResearchLedger::new(vec![]);
        assert!(
            ledger
                .register_sub_questions(vec!["a".into(), "b".into()])
                .await
                .is_err()
        );
        ledger
            .register_sub_questions(vec!["a".into(), "b".into(), "c".into()])
            .await
            .unwrap();
        let s1 = ledger
            .record_source(
                "https://blog.example".into(),
                "Blog".into(),
                SourceKind::Secondary,
                true,
                None,
            )
            .await
            .unwrap();
        assert_eq!(s1, "S1");
        assert!(
            ledger
                .record_evidence(1, "S9".into(), "x".into(), None)
                .await
                .is_err()
        );
        ledger
            .record_evidence(1, s1, "claim".into(), Some("quote".into()))
            .await
            .unwrap();

        let review = ledger.review_ledger().await.unwrap();
        assert!(review.contains("Q2 has no evidence"));
        // Sources are recorded, so the way out of an empty sub-question is record_evidence.
        assert!(review.contains("call record_evidence for each claim"));
        assert!(!review.contains("no source is recorded"));
        assert!(review.contains("S1 is secondary with no primary replacement"));

        ledger
            .record_source(
                "https://docs.example".into(),
                "Docs".into(),
                SourceKind::Primary,
                true,
                Some("S1".into()),
            )
            .await
            .unwrap();
        let review = ledger.review_ledger().await.unwrap();
        assert!(!review.contains("S1 is secondary"));
        assert_eq!(ledger.snapshot().sources.len(), 2);
    }

    #[tokio::test]
    async fn review_asks_for_the_evidence_of_every_source() {
        let ledger = ResearchLedger::new(vec![]);
        ledger
            .register_sub_questions(vec!["a".into(), "b".into(), "c".into()])
            .await
            .unwrap();
        // Nothing read yet: the only honest way out is to say the sources don't cover it.
        let review = ledger.review_ledger().await.unwrap();
        assert!(review.contains("Q1 has no evidence, no source is recorded for it"));

        let s1 = ledger
            .record_source(
                "https://docs.example".into(),
                "Docs".into(),
                SourceKind::Primary,
                true,
                None,
            )
            .await
            .unwrap();
        let review = ledger.review_ledger().await.unwrap();
        assert!(review.contains("S1 has no evidence recorded"));
        assert!(review.contains("Q1 has no evidence, call record_evidence"));

        ledger
            .record_evidence(1, s1, "claim".into(), None)
            .await
            .unwrap();
        let review = ledger.review_ledger().await.unwrap();
        assert!(!review.contains("S1 has no evidence"));
        assert!(!review.contains("Q1 has no evidence"));
        assert!(review.contains("Q2 has no evidence"));
    }
}
