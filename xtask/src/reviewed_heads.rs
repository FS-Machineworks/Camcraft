//! Counted-review scanner for `cargo xtask merge-plan --reviewed-heads` (#5280).
//! Evaluates collaborator status, `Agent:` id and account vs PR author, `RULE_FROM`
//! (PR #5253 merge timestamp) for legacy reviews without `Agent:`, `Level:` and
//! evidence table rows, GraphQL `editor` / `lastEditedAt`, and current or open-time `P1`.
//! Provenance: our own review process tooling (`AGENTS.md` Review tier / Only
//! collaborators' reviews count / Each record names its agent).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use regex::Regex;

use crate::json::{self, Json};

/// One review or PR comment record fetched for a PR head.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewRecord {
    pub author: String,
    pub editor: Option<String>,
    pub last_edited_at: Option<String>,
    pub timestamp: String,
    pub body: String,
}

/// One open, non-draft PR to evaluate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadyPr {
    pub number: u32,
    pub author: String,
    pub head: String,
    pub created_at: String,
    pub body: String,
    pub files: Vec<String>,
    pub closing_issues: Vec<u32>,
    pub commit_messages: Vec<String>,
    pub records: Vec<ReviewRecord>,
}

/// Result of counting valid reviews on `pr`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadCount {
    pub number: u32,
    pub author: String,
    pub head: String,
    pub have: usize,
    pub need: usize,
    pub agents: Vec<String>,
}

fn agent_re() -> Option<&'static Regex> {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^Agent:\s*([^\r\n]+)").ok()).as_ref()
}

fn issue_re() -> Option<&'static Regex> {
    static RE: OnceLock<Option<Regex>> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?:Fixes|Refs)\s+#([0-9]+)").ok()).as_ref()
}

/// Extract `(agent_id, account)` from the first `Agent: <id> [· <account>]` line.
pub fn extract_agent_and_account(text: &str) -> Option<(String, Option<String>)> {
    let line = agent_re()?.captures(text)?.get(1)?.as_str().trim();
    if let Some((id, acct)) = line.split_once('·') {
        let id = id.trim();
        let acct = acct.trim();
        if id.is_empty() {
            return None;
        }
        Some((id.to_string(), (!acct.is_empty()).then(|| acct.to_string())))
    } else if line.is_empty() {
        None
    } else {
        Some((line.to_string(), None))
    }
}

/// Extract `Agent: <id>` (first `Agent:` line, trimmed before `·` or EOL).
pub fn extract_agent(text: &str) -> Option<String> {
    extract_agent_and_account(text).map(|(id, _)| id)
}

/// Extract linked issue numbers from `Fixes #N` / `Refs #N` in `body`.
pub fn linked_issues(body: &str) -> Vec<u32> {
    let Some(re) = issue_re() else {
        return Vec::new();
    };
    let mut out: Vec<u32> = re
        .captures_iter(body)
        .filter_map(|c| c.get(1)?.as_str().parse().ok())
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn pr_linked_issues(pr: &ReadyPr) -> Vec<u32> {
    let mut out = pr.closing_issues.clone();
    out.extend(linked_issues(&pr.body));
    for msg in &pr.commit_messages {
        out.extend(linked_issues(msg));
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// True when the PR touches safety-floor paths (`AGENTS.md` A safety PR is read from the diff).
pub fn is_safety_pr(files: &[String]) -> bool {
    files.iter().any(|p| {
        p.starts_with("assets/posts/")
            || p.starts_with("crates/geometry/src/")
            || ["motion", "pathkernel", "sim", "post", "gcode", "cl"]
                .iter()
                .any(|k| p.starts_with(&format!("crates/{k}/")))
    })
}

fn extract_level(body: &str) -> Option<&'static str> {
    for line in body.lines() {
        let Some(rest) = line.trim().strip_prefix("Level:") else {
            continue;
        };
        let v = rest.trim();
        for (prefix, canon) in [("safety floor", "safety floor"), ("normal", "normal")] {
            if let Some(tail) = v.strip_prefix(prefix) {
                let ok_tail = tail.is_empty()
                    || tail.starts_with(|c: char| c.is_whitespace() || matches!(c, '(' | ':' | '·' | '-' | ','));
                if ok_tail {
                    return Some(canon);
                }
            }
        }
    }
    None
}

fn is_not_built(body: &str) -> bool {
    body.lines().any(|l| {
        let t = l.trim();
        t.starts_with("Not built") || t.starts_with("**Verdict: Not built") || t.starts_with("Verdict: Not built")
    })
}

fn has_evidence_table(body: &str) -> bool {
    let mut saw_sep = false;
    for line in body.lines() {
        let t = line.trim();
        if !t.starts_with('|') {
            continue;
        }
        if t.contains("---") {
            saw_sep = true;
            continue;
        }
        if saw_sep {
            return true;
        }
    }
    false
}

fn marker_prefix(head: &str) -> String {
    format!("<!-- pr-reviewer: {head} -->")
}

/// Count valid reviews for `pr` given collaborators, `RULE_FROM`, and the set of
/// linked issues that are `P1` now or were `P1` when `pr` opened.
pub fn count_pr(
    pr: &ReadyPr,
    collaborators: &BTreeSet<String>,
    rule_from: &str,
    p1_issues: &BTreeSet<u32>,
) -> HeadCount {
    let issues = pr_linked_issues(pr);
    let is_p1 = issues.iter().any(|n| p1_issues.contains(n));
    let need_safety = is_p1 || is_safety_pr(&pr.files);
    let need = if is_p1 { 2 } else { 1 };
    let pr_agent = extract_agent(&pr.body);
    let marker = marker_prefix(&pr.head);
    let mut counted: BTreeSet<String> = BTreeSet::new();

    for rec in &pr.records {
        if !collaborators.contains(&rec.author) || !rec.body.starts_with(&marker) {
            continue;
        }
        if let Some(editor) = &rec.editor
            && !editor.is_empty()
            && editor != &rec.author
        {
            continue;
        }
        if rec.last_edited_at.as_deref().is_some_and(|s| !s.is_empty())
            && rec.editor.as_deref().is_none_or(str::is_empty)
        {
            continue;
        }
        let Some((agent, account)) = extract_agent_and_account(&rec.body) else {
            if !rec.timestamp.is_empty() && rec.timestamp.as_str() < rule_from {
                counted.insert(format!("old:{}", rec.author));
            }
            continue;
        };
        if account.as_deref() != Some(rec.author.as_str()) {
            continue;
        }
        if pr_agent.as_deref() == Some(agent.as_str()) || is_not_built(&rec.body) {
            continue;
        }
        let Some(level) = extract_level(&rec.body) else {
            continue;
        };
        if need_safety && level != "safety floor" {
            continue;
        }
        if !has_evidence_table(&rec.body) {
            continue;
        }
        counted.insert(agent);
    }

    let agents: Vec<String> = counted.into_iter().collect();
    HeadCount {
        number: pr.number,
        author: pr.author.clone(),
        head: pr.head.clone(),
        have: agents.len(),
        need,
        agents,
    }
}

/// Format counted heads as `<number> <author> <head> <have>/<need> <agents_csv>`.
pub fn format_counts(counts: &[HeadCount]) -> String {
    let mut out = String::new();
    for c in counts {
        let agents = if c.agents.is_empty() { "-".to_string() } else { c.agents.join(",") };
        out.push_str(&format!("{} {} {} {}/{} {}\n", c.number, c.author, c.head, c.have, c.need, agents));
    }
    out
}

/// Determine whether an issue had `P1` at `pr_created_at` or at the end of `events`.
pub fn issue_is_p1_for_pr(events: &[(String, String, String)], pr_created_at: &str) -> bool {
    let mut at_open = false;
    let mut now = false;
    for (ev, label, at) in events {
        if label == "P1" {
            let active = ev == "labeled";
            if ev == "labeled" || ev == "unlabeled" {
                now = active;
                if at.as_str() <= pr_created_at {
                    at_open = active;
                }
            }
        }
    }
    at_open || now
}

const PR_QUERY: &str = "query($owner:String!, $name:String!, $number:Int!) { repository(owner:$owner, name:$name) { pullRequest(number:$number) { number isDraft state createdAt headRefOid body author { login } closingIssuesReferences(first:50) { nodes { number } } commits(last:100) { nodes { commit { message } } } files(first:100) { pageInfo { hasNextPage endCursor } nodes { path } } reviews(first:100) { pageInfo { hasNextPage endCursor } nodes { author { login } editor { login } lastEditedAt submittedAt body } } comments(first:100) { pageInfo { hasNextPage endCursor } nodes { author { login } editor { login } lastEditedAt createdAt body } } } } }";

fn parse_record(node: &Json, ts_key: &str) -> Option<ReviewRecord> {
    let author = node.get("author")?.text("login")?.to_string();
    let editor = node.get("editor").and_then(|e| e.text("login")).map(str::to_string);
    let last_edited_at = node.text("lastEditedAt").map(str::to_string);
    let timestamp = node.text(ts_key).unwrap_or_default().to_string();
    let body = node.text("body").unwrap_or_default().to_string();
    Some(ReviewRecord { author, editor, last_edited_at, timestamp, body })
}

fn page_cursor(conn: &Json) -> Option<String> {
    let info = conn.get("pageInfo")?;
    if info.get("hasNextPage")?.is_true() {
        info.text("endCursor").map(str::to_string)
    } else {
        None
    }
}

fn page_conn(
    (owner, name, num_s): (&str, &str, &str),
    field: &str,
    selection: &str,
    mut cursor: Option<String>,
    gh: &mut impl FnMut(&[&str]) -> Result<String, String>,
    mut on_node: impl FnMut(&Json),
) -> Result<(), String> {
    while let Some(after) = cursor {
        let q = format!(
            "query($owner:String!, $name:String!, $number:Int!, $after:String!) {{ repository(owner:$owner, name:$name) {{ pullRequest(number:$number) {{ {field}(first:100, after:$after) {{ pageInfo {{ hasNextPage endCursor }} nodes {{ {selection} }} }} }} }} }}"
        );
        let raw = gh(&[
            "api",
            "graphql",
            "-f",
            &format!("query={q}"),
            "-F",
            &format!("owner={owner}"),
            "-F",
            &format!("name={name}"),
            "-F",
            &format!("number={num_s}"),
            "-F",
            &format!("after={after}"),
        ])?;
        let doc = json::parse(&raw).ok_or_else(|| format!("bad graphql page JSON for #{num_s} {field}"))?;
        let conn = doc
            .get("data")
            .and_then(|d| d.get("repository"))
            .and_then(|r| r.get("pullRequest"))
            .and_then(|p| p.get(field))
            .ok_or_else(|| format!("missing {field} connection for #{num_s}"))?;
        for node in conn.get("nodes").map(Json::items).unwrap_or_default() {
            on_node(node);
        }
        cursor = page_cursor(conn);
    }
    Ok(())
}

/// Parse one GraphQL `pullRequest` JSON response into a [`ReadyPr`] (if open and not draft).
pub fn parse_pr_json(
    raw: &str,
    owner: &str,
    name: &str,
    num: u32,
    mut gh: impl FnMut(&[&str]) -> Result<String, String>,
) -> Result<Option<ReadyPr>, String> {
    let doc = json::parse(raw).ok_or_else(|| format!("bad graphql JSON for #{num}"))?;
    let pr = doc
        .get("data")
        .and_then(|d| d.get("repository"))
        .and_then(|r| r.get("pullRequest"))
        .ok_or_else(|| format!("missing pullRequest in graphql response for #{num}"))?;
    if pr.get("isDraft").is_some_and(Json::is_true) || pr.text("state") != Some("OPEN") {
        return Ok(None);
    }
    let author = pr.get("author").and_then(|a| a.text("login")).unwrap_or_default().to_string();
    let head = pr.text("headRefOid").ok_or_else(|| format!("missing headRefOid for #{num}"))?.to_string();
    let created_at = pr.text("createdAt").unwrap_or_default().to_string();
    let body = pr.text("body").unwrap_or_default().to_string();

    let mut closing_issues = Vec::new();
    if let Some(nodes) = pr.get("closingIssuesReferences").and_then(|c| c.get("nodes")) {
        for n in nodes.items() {
            if let Some(Json::Num(v)) = n.get("number")
                && *v >= 0.0
            {
                closing_issues.push(*v as u32);
            }
        }
    }
    let mut commit_messages = Vec::new();
    if let Some(nodes) = pr.get("commits").and_then(|c| c.get("nodes")) {
        for n in nodes.items() {
            if let Some(msg) = n.get("commit").and_then(|c| c.text("message")) {
                commit_messages.push(msg.to_string());
            }
        }
    }

    let num_s = num.to_string();
    let mut files = Vec::new();
    if let Some(conn) = pr.get("files") {
        for n in conn.get("nodes").map(Json::items).unwrap_or_default() {
            if let Some(p) = n.text("path") {
                files.push(p.to_string());
            }
        }
        page_conn((owner, name, &num_s), "files", "path", page_cursor(conn), &mut gh, |n| {
            if let Some(p) = n.text("path") {
                files.push(p.to_string());
            }
        })?;
    }

    let mut records = Vec::new();
    if let Some(conn) = pr.get("reviews") {
        for n in conn.get("nodes").map(Json::items).unwrap_or_default() {
            if let Some(r) = parse_record(n, "submittedAt") {
                records.push(r);
            }
        }
        page_conn((owner, name, &num_s), "reviews", "author { login } editor { login } lastEditedAt submittedAt body", page_cursor(conn), &mut gh, |n| {
            if let Some(r) = parse_record(n, "submittedAt") {
                records.push(r);
            }
        })?;
    }
    if let Some(conn) = pr.get("comments") {
        for n in conn.get("nodes").map(Json::items).unwrap_or_default() {
            if let Some(r) = parse_record(n, "createdAt") {
                records.push(r);
            }
        }
        page_conn((owner, name, &num_s), "comments", "author { login } editor { login } lastEditedAt createdAt body", page_cursor(conn), &mut gh, |n| {
            if let Some(r) = parse_record(n, "createdAt") {
                records.push(r);
            }
        })?;
    }

    Ok(Some(ReadyPr { number: num, author, head, created_at, body, files, closing_issues, commit_messages, records }))
}

/// Query GitHub via `gh` and print reviewed-head counts for open ready PRs (or `filter_pr`).
pub fn run(repo: Option<&str>, filter_pr: Option<u32>, mut gh: impl FnMut(&[&str]) -> Result<String, String>) -> Result<String, String> {
    let repo = match repo {
        Some(r) => r.to_string(),
        None => gh(&["repo", "view", "--json", "nameWithOwner", "--jq", ".nameWithOwner"])?.trim().to_string(),
    };
    let (owner, name) = repo.split_once('/').ok_or_else(|| format!("bad repo '{repo}'"))?;
    let collabs_raw = gh(&["api", &format!("repos/{repo}/collaborators"), "--paginate", "--jq", ".[] | select(.permissions.push) | .login"])?;
    let collaborators: BTreeSet<String> = collabs_raw.lines().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect();
    let rule_from = gh(&["pr", "view", "5253", "--repo", &repo, "--json", "mergedAt", "--jq", ".mergedAt // \"9999\""])?.trim().to_string();
    let p1_raw = gh(&["issue", "list", "--repo", &repo, "--label", "P1", "--state", "open", "--limit", "200", "--json", "number", "--jq", ".[].number"])?;
    let open_p1: BTreeSet<u32> = p1_raw.lines().filter_map(|s| s.trim().parse().ok()).collect();

    let pr_numbers: Vec<u32> = if let Some(n) = filter_pr {
        vec![n]
    } else {
        let list = gh(&["pr", "list", "--repo", &repo, "--state", "open", "--limit", "200", "--json", "number,isDraft", "--jq", ".[] | select(.isDraft|not) | .number"])?;
        list.lines().filter_map(|s| s.trim().parse().ok()).collect()
    };

    let mut counts = Vec::new();
    let mut timeline_cache: BTreeMap<u32, Vec<(String, String, String)>> = BTreeMap::new();
    for num in pr_numbers {
        let num_s = num.to_string();
        let raw = gh(&["api", "graphql", "-f", &format!("query={PR_QUERY}"), "-F", &format!("owner={owner}"), "-F", &format!("name={name}"), "-F", &format!("number={num_s}")])?;
        let Some(pr) = parse_pr_json(&raw, owner, name, num, &mut gh)? else {
            if filter_pr.is_some() {
                return Err(format!("PR #{num} is not open or is a draft"));
            }
            continue;
        };
        let mut p1_for_pr = open_p1.clone();
        for iss in pr_linked_issues(&pr) {
            if !p1_for_pr.contains(&iss) {
                let evs = match timeline_cache.get(&iss) {
                    Some(v) => v,
                    None => {
                        let raw_evs = gh(&["api", &format!("repos/{repo}/issues/{iss}/events"), "--paginate", "--jq", ".[] | select(.event==\"labeled\" or .event==\"unlabeled\") | [.event, .label.name, .created_at] | @tsv"])?;
                        let parsed = raw_evs.lines().filter_map(|l| {
                            let mut it = l.split('\t');
                            Some((it.next()?.to_string(), it.next()?.to_string(), it.next()?.to_string()))
                        }).collect();
                        timeline_cache.entry(iss).or_insert(parsed)
                    }
                };
                if issue_is_p1_for_pr(evs, &pr.created_at) {
                    p1_for_pr.insert(iss);
                }
            }
        }
        counts.push(count_pr(&pr, &collaborators, &rule_from, &p1_for_pr));
    }

    if filter_pr.is_none() {
        counts.retain(|c| c.have < c.need);
    }
    Ok(format_counts(&counts))
}
