//! Compact terminal view of the agent's steps: one short line per finished tool call, with
//! consecutive `record_evidence` calls folded into a single counter line. Full tool inputs go to
//! the `<out>.tools.jsonl` log instead.

use std::collections::{BTreeSet, HashMap};
use std::io::{self, IsTerminal, Write};

use serde_json::Value;
use strands::{ToolResultBlock, ToolResultContent, ToolResultStatus, ToolUse};

const DETAIL_WIDTH: usize = 90;

pub struct Progress {
    tty: bool,
    /// The model's streamed text left the cursor mid-line.
    mid_text: bool,
    /// The open run of consecutive `record_evidence` calls.
    evidence: Option<EvidenceRun>,
    /// The agent's tools, to name the ones a script calls.
    tools: Vec<String>,
    /// The label of each finished call by tool use ID, to say whose result `retrieve_context`
    /// reads back.
    labels: HashMap<String, String>,
}

#[derive(Default)]
struct EvidenceRun {
    recorded: usize,
    failed: usize,
    sub_questions: BTreeSet<u64>,
}

impl EvidenceRun {
    fn line(&self, tty: bool) -> String {
        let questions: Vec<String> = self.sub_questions.iter().map(|q| format!("Q{q}")).collect();
        let mut detail = format!(
            "{} item{} ({})",
            self.recorded,
            if self.recorded == 1 { "" } else { "s" },
            questions.join(" ")
        );
        if self.failed > 0 {
            detail.push_str(&format!(", {} rejected", self.failed));
        }
        row(tty, self.failed == 0, "evidence", &detail)
    }
}

impl Progress {
    /// `tools` are the names of the tools the agent can call.
    pub fn new(tools: impl IntoIterator<Item = String>) -> Self {
        Self {
            tty: io::stderr().is_terminal(),
            mid_text: false,
            evidence: None,
            tools: tools.into_iter().collect(),
            labels: HashMap::new(),
        }
    }

    /// Streams a chunk of the model's own text to stdout.
    pub fn text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.close_evidence();
        print!("{text}");
        let _ = io::stdout().flush();
        self.mid_text = !text.ends_with('\n');
    }

    /// Prints a status message such as `[done: end_turn]` on its own line.
    pub fn note(&mut self, message: &str) {
        self.close_evidence();
        self.break_text();
        eprintln!("{message}");
    }

    /// Reports one finished tool call.
    pub fn tool_done(&mut self, call: &ToolUse, result: &ToolResultBlock) {
        let input = &call.input;
        let text = result_text(result);
        let (ok, error) = outcome(input, result.status == ToolResultStatus::Success, &text);
        let error = || error.clone();
        let label = label(&call.name);
        self.labels
            .insert(call.tool_use_id.clone(), label.to_string());

        if call.name == "record_evidence" {
            self.break_text();
            let run = self.evidence.get_or_insert_with(EvidenceRun::default);
            if ok {
                run.recorded += 1;
                if let Some(q) = input.get("sub_question").and_then(Value::as_u64) {
                    run.sub_questions.insert(q);
                }
            } else {
                run.failed += 1;
            }
            if self.tty {
                eprint!("\r\x1b[2K{}", run.line(true));
            }
            return;
        }

        self.close_evidence();
        self.break_text();
        let field = |key: &str| {
            input
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let detail = match call.name.as_str() {
            "web_search" | "search_memory" => quoted(&field("query")),
            "web_fetch" => short_url(&field("url")),
            "record_source" => format!("{} {}", first_line(&text), field("title")),
            "flag_claim" => field("claim"),
            "programmatic_tool_caller" => script_calls(&field("code"), &self.tools),
            "retrieve_context" => {
                let source = self.labels.get(&field("reference"));
                retrieved(source.map(String::as_str), input)
            }
            "list_attached_documents" => first_line(&text),
            "review_ledger" => "ledger checked".to_string(),
            "register_sub_questions" => {
                let questions: Vec<&str> = input
                    .get("questions")
                    .and_then(Value::as_array)
                    .map(|qs| qs.iter().filter_map(Value::as_str).collect())
                    .unwrap_or_default();
                eprintln!(
                    "{}",
                    row(
                        self.tty,
                        ok,
                        "plan",
                        &format!("{} sub-questions", questions.len())
                    )
                );
                for (i, q) in questions.iter().enumerate() {
                    eprintln!(
                        "               Q{} {}",
                        i + 1,
                        truncate(q, DETAIL_WIDTH - 3)
                    );
                }
                if !ok {
                    eprintln!("               {}", truncate(&error(), DETAIL_WIDTH));
                }
                return;
            }
            _ => first_string(input),
        };
        let detail = if ok {
            detail
        } else {
            // Keep the reason visible: shorten the detail, not the reason, which gets at least 40
            // characters and whatever the detail leaves.
            let detail = first_line(&detail);
            let room = (DETAIL_WIDTH - 4).saturating_sub(detail.chars().count());
            let reason = truncate(&error(), room.max(40));
            if detail.is_empty() {
                format!("({reason})")
            } else {
                format!(
                    "{}  ({reason})",
                    truncate(&detail, DETAIL_WIDTH - reason.chars().count() - 4)
                )
            }
        };
        eprintln!("{}", row(self.tty, ok, label, &detail));
    }

    /// Ends any open evidence run and text line, for example before the final summary.
    pub fn finish(&mut self) {
        self.close_evidence();
        self.break_text();
    }

    fn break_text(&mut self) {
        if self.mid_text {
            println!();
            let _ = io::stdout().flush();
            self.mid_text = false;
        }
    }

    fn close_evidence(&mut self) {
        if let Some(run) = self.evidence.take() {
            if self.tty {
                eprintln!();
            } else {
                eprintln!("{}", run.line(false));
            }
        }
    }
}

/// The short name a tool's calls are shown under.
fn label(tool: &str) -> &str {
    match tool {
        "web_search" => "search",
        "search_memory" => "memory",
        "web_fetch" => "fetch",
        "read" | "read_file" => "read",
        "record_source" => "source",
        "record_evidence" => "evidence",
        "flag_claim" => "flag",
        "programmatic_tool_caller" => "script",
        "retrieve_context" => "context",
        "list_attached_documents" => "docs",
        "review_ledger" => "review",
        "register_sub_questions" => "plan",
        other => other,
    }
}

/// The tools a `programmatic_tool_caller` script calls: the calls it makes do not come back as
/// tool calls of their own.
fn script_calls(code: &str, tools: &[String]) -> String {
    let called: Vec<&str> = tools
        .iter()
        .map(String::as_str)
        .filter(|tool| *tool != "programmatic_tool_caller" && calls(code, tool))
        .collect();
    if called.is_empty() {
        "no tool calls".to_string()
    } else {
        format!("calls {}", called.join(", "))
    }
}

/// Whether `code` has `name(` with `name` not part of a longer name or an attribute.
fn calls(code: &str, name: &str) -> bool {
    let call = format!("{name}(");
    code.match_indices(&call).any(|(at, _)| {
        !code[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.')
    })
}

/// What a `retrieve_context` call reads: the offloaded result of an earlier call (labelled
/// `source` when known), whole, a span of lines or the lines matching a pattern.
fn retrieved(source: Option<&str>, input: &Value) -> String {
    let mut detail = match source {
        Some(label) => format!("{label} result"),
        None => "earlier result".to_string(),
    };
    let line = |key: &str| {
        input
            .pointer(&format!("/line_range/{key}"))
            .and_then(Value::as_u64)
    };
    if let (Some(start), Some(end)) = (line("start"), line("end")) {
        detail.push_str(&format!(", lines {start}-{end}"));
    }
    if let Some(pattern) = input.get("pattern").and_then(Value::as_str) {
        detail.push_str(&format!(", matching {}", quoted(pattern)));
    }
    detail
}

/// `  ✓ label     detail`, with a red ✗ for failures when writing to a terminal.
fn row(tty: bool, ok: bool, label: &str, detail: &str) -> String {
    let mark = match (ok, tty) {
        (true, true) => "\x1b[32m✓\x1b[0m",
        (false, true) => "\x1b[31m✗\x1b[0m",
        (true, false) => "✓",
        (false, false) => "✗",
    };
    let detail = truncate(&first_line(detail), DETAIL_WIDTH);
    if tty {
        format!("  {mark} \x1b[2m{label:<9}\x1b[0m {detail}")
    } else {
        format!("  {mark} {label:<9} {detail}")
    }
}

/// Whether the call worked, and a one-line reason when it didn't. `web_fetch` reports failed
/// fetches (HTTP errors, timeouts) as a successful result reading `Failed to fetch <url>: <reason>`,
/// an unavailable `web_search` says so in its text, and a failed script ends with its Python
/// exception.
fn outcome(input: &Value, success: bool, text: &str) -> (bool, String) {
    let url = input.get("url").and_then(Value::as_str).unwrap_or_default();
    if let Some(reason) = text.strip_prefix(&format!("Failed to fetch {url}: ")) {
        let reason = first_line(reason);
        // curl's `(22) The requested URL returned error: 403` reads better as `HTTP 403`.
        return match reason.split_once("returned error: ") {
            Some((_, code)) => (false, format!("HTTP {}", code.trim())),
            None => (false, reason),
        };
    }
    if text.contains("web_search is unavailable") {
        return (false, "web search unavailable".to_string());
    }
    (success, failure_reason(text))
}

/// The first line of a failed call's text, except for `programmatic_tool_caller`, which reports
/// `Error: <what the script printed>\n\nExecution error:\n<traceback>`, or
/// `Execution error: <reason>` when the script did not raise: the reason is what follows the last
/// `Execution error:`, and for a traceback its last line, the exception.
fn failure_reason(text: &str) -> String {
    match text.rsplit_once("Execution error:") {
        Some((_, rest)) => rest
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or_default()
            .trim()
            .to_string(),
        None => first_line(text),
    }
}

fn result_text(result: &ToolResultBlock) -> String {
    result
        .content
        .iter()
        .find_map(|c| match c {
            ToolResultContent::Text(t) => Some(t.text.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

fn first_string(input: &Value) -> String {
    input
        .as_object()
        .and_then(|o| o.values().find_map(Value::as_str))
        .unwrap_or_default()
        .to_string()
}

fn quoted(s: &str) -> String {
    format!("\"{s}\"")
}

fn short_url(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.strip_prefix("www.")
        .unwrap_or(rest)
        .trim_end_matches('/')
        .to_string()
}

fn first_line(s: &str) -> String {
    s.lines()
        .find(|l| !l.trim().is_empty())
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let cut: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{}…", cut.trim_end())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_urls_and_text() {
        assert_eq!(
            short_url("https://www.mercosur.int/quienes-somos/"),
            "mercosur.int/quienes-somos"
        );
        assert_eq!(truncate("abcdef", 4), "abc…");
        assert_eq!(truncate("añ", 4), "añ");
        assert_eq!(first_line("\n  error: 404\nmore"), "error: 404");
    }

    #[test]
    fn detects_soft_failures() {
        let fetch = serde_json::json!({"url": "https://example.com/x"});
        let (ok, reason) = outcome(
            &fetch,
            true,
            "Failed to fetch https://example.com/x: HTTP 404 Not Found",
        );
        assert!(!ok);
        assert_eq!(reason, "HTTP 404 Not Found");
        assert!(outcome(&fetch, true, "# Example page").0);
        let curl = "Failed to fetch https://example.com/x: curl: (22) The requested URL returned error: 403";
        assert_eq!(outcome(&fetch, true, curl).1, "HTTP 403");
    }

    #[test]
    fn keeps_the_exception_of_a_failed_script() {
        let script = serde_json::json!({"code": "print(1)"});
        let traceback = "Error: Execution error:\nTraceback (most recent call last):\n  \
                         File \"<programmatic_tool_caller>\", line 17, in <module>\n    \
                         rs=await asyncio.gather(*[...])\n             ~~~~~~~\n\
                         NameError: name 'asyncio' is not defined";
        assert_eq!(
            outcome(&script, false, traceback),
            (
                false,
                "NameError: name 'asyncio' is not defined".to_string()
            )
        );
        let printed_first = "Error: step 1\n\nExecution error:\nTraceback (most recent call \
                             last):\n  File \"<x>\", line 2\nValueError: late\n";
        assert_eq!(outcome(&script, false, printed_first).1, "ValueError: late");
        let timeout = "Error: start\n\nExecution error: timed out after 0.3 seconds.";
        assert_eq!(
            outcome(&script, false, timeout).1,
            "timed out after 0.3 seconds."
        );
        assert_eq!(
            outcome(&script, false, "Error: no such tool").1,
            "Error: no such tool"
        );
    }

    #[test]
    fn names_the_tools_a_script_calls() {
        let tools: Vec<String> = [
            "web_search",
            "web_fetch",
            "record_source",
            "programmatic_tool_caller",
        ]
        .map(String::from)
        .to_vec();
        let code = "import asyncio\nrs = await asyncio.gather(*[web_fetch(url=u, prompt=p) for u in urls])\n\
                    print(json.dumps(rs))";
        assert_eq!(script_calls(code, &tools), "calls web_fetch");
        let both = "r = await web_search(query='x')\nawait record_source(url=r)";
        assert_eq!(
            script_calls(both, &tools),
            "calls web_search, record_source"
        );
        // Not a call: a longer name, an attribute or a mention.
        let none = "my_web_fetch(1); x.web_search(2); print('web_fetch')";
        assert_eq!(script_calls(none, &tools), "no tool calls");
    }

    #[test]
    fn says_whose_result_is_read_back() {
        let whole = serde_json::json!({"reference": "toolu_1"});
        assert_eq!(retrieved(Some("script"), &whole), "script result");
        let span =
            serde_json::json!({"reference": "toolu_1", "line_range": {"start": 20, "end": 140}});
        assert_eq!(retrieved(None, &span), "earlier result, lines 20-140");
        let grep = serde_json::json!({"reference": "toolu_1", "pattern": "FIPS 203"});
        assert_eq!(
            retrieved(Some("fetch"), &grep),
            "fetch result, matching \"FIPS 203\""
        );
    }
}
