use std::collections::{BTreeMap, BTreeSet};

use crate::release_notes::{fetch_known_issues, fetch_merged_prs, parse};
use crate::release_notes_fmt::{
    build_changelog_rows, extract_changelog_line, extract_issue_refs, is_breaking,
    parse_merge_pr_number, render_release_notes_section, update_changelog, update_release_notes,
    ChangelogEntry, KnownIssue, MergedCommit, NotesInput, PrMeta,
};

#[test]
fn parses_merge_pr_numbers_and_changelog_lines() {
    assert_eq!(parse_merge_pr_number("Merge pull request #5456 from mkinney/issue/5443"), Some(5456));
    assert_eq!(parse_merge_pr_number("Merge branch 'main'"), None);

    assert_eq!(
        extract_changelog_line("Summary\nChangelog: Fixed the rapid height.\nFixes #100\n"),
        Some(ChangelogEntry::Text("Fixed the rapid height.".into()))
    );
    assert_eq!(
        extract_changelog_line("Changelog: none\n"),
        Some(ChangelogEntry::None)
    );
    assert_eq!(
        extract_changelog_line("Changelog: none (internal refactor only)\n"),
        Some(ChangelogEntry::None)
    );
    assert_eq!(extract_changelog_line("No changelog line here.\n"), None);
    assert_eq!(
        extract_issue_refs("Refs #20\nFixes #10\n", &[10, 30]),
        vec![10, 20, 30]
    );
    assert!(is_breaking("feat!: bump format", ""));
    assert!(is_breaking("feat: something", "BREAKING CHANGE: old files refused"));
    assert!(!is_breaking("fix(post): minor", "no breaking"));
}

#[test]
fn builds_changelog_rows_with_fallback_and_none_omission() {
    let commits = vec![
        MergedCommit {
            sha: "aaa111111".into(),
            date: "2026-12-04".into(),
            pr: 501,
            subject: "Merge pull request #501 from user/feat".into(),
        },
        MergedCommit {
            sha: "bbb222222".into(),
            date: "2026-12-04".into(),
            pr: 502,
            subject: "Merge pull request #502 from user/docs".into(),
        },
        MergedCommit {
            sha: "ccc333333".into(),
            date: "2026-12-03".into(),
            pr: 503,
            subject: "Merge pull request #503 from user/no-line".into(),
        },
    ];
    let mut prs = BTreeMap::new();
    prs.insert(
        501,
        PrMeta {
            number: 501,
            title: "feat(post): support fanuc".into(),
            body: "Changelog: Added Fanuc mode.\nFixes #99\n".into(),
            closing_issues: vec![99],
        },
    );
    prs.insert(
        502,
        PrMeta {
            number: 502,
            title: "docs: update guide".into(),
            body: "Changelog: none\n".into(),
            closing_issues: vec![],
        },
    );
    prs.insert(
        503,
        PrMeta {
            number: 503,
            title: "fix(ui): minor tweak".into(),
            body: "Body without changelog line.\nRefs #88\n".into(),
            closing_issues: vec![],
        },
    );

    let known = vec![KnownIssue {
        number: 400,
        priority: "P1",
        title: "Cutter gouges wall".into(),
    }];
    let input = NotesInput {
        version: "0.30.0",
        from: "v0.29.0",
        date: "2026-12-04",
        cut_line: "2026-12-04T07:00Z",
        commits: &commits,
        prs: &prs,
        known_issues: &known,
        process_versions: Some(("180", "181")),
    };

    let rows = build_changelog_rows(&input);
    assert_eq!(
        rows,
        vec![
            "| aaa111111 | 2026-12-04 | Added Fanuc mode. (#99, PR #501) | 0.30.0 |",
            "| ccc333333 | 2026-12-03 | Merge pull request #503 from user/no-line (#88, PR #503) | 0.30.0 |",
        ]
    );

    let existing_cl = "# Changelog\n\n| Commit | Date | Change | Version |\n|---|---|---|---|\n| ddd444444 | 2026-12-02 | Prior unreleased row (PR #499) | Unreleased |\n| eee555555 | 2026-12-01 | Old shipped item (PR #400) | 0.29.0 |\n";
    let updated_cl = update_changelog(existing_cl, &rows, "0.30.0").expect("changelog");
    assert!(updated_cl.contains("| ddd444444 | 2026-12-02 | Prior unreleased row (PR #499) | 0.30.0 |"));
    assert!(!updated_cl.contains("| Unreleased |"));
    let updated_cl_again = update_changelog(&updated_cl, &rows, "0.30.0").expect("idempotent");
    assert_eq!(updated_cl, updated_cl_again);

    let section = render_release_notes_section(&input);
    assert!(section.contains("# CamCraft 0.30.0 (clean-room implementation)"));
    assert!(section.contains("3 pull request(s) merged since v0.29.0."));
    assert!(section.contains("- #400 (P1): Cutter gouges wall"));
    assert!(section.contains("`PROCESS_VERSION` went from 180 to 181"));

    let existing_rn = "# CamCraft 0.29.0 (clean-room implementation)\n\nOld notes.\n";
    let updated_rn = update_release_notes(existing_rn, "0.30.0", &section).expect("notes");
    assert!(updated_rn.starts_with("# CamCraft 0.30.0"));
    assert!(updated_rn.contains("\n---\n\n# CamCraft 0.29.0"));
    let updated_rn_again = update_release_notes(&updated_rn, "0.30.0", &section).expect("notes idempotent");
    assert_eq!(updated_rn, updated_rn_again);
}

#[test]
fn filters_cut_list_from_known_issues_and_fetches_missing_prs() {
    let mut cut_list = BTreeSet::new();
    cut_list.insert(101);
    let mut gh = |args: &[&str]| -> Result<String, String> {
        match (args.first().copied(), args.get(1).copied()) {
            (Some("issue"), Some("list")) => Ok(r#"[
                {"number":101,"title":"Included in cut-list arg","labels":[{"name":"P1"}]},
                {"number":102,"title":"Included by cut-list label","labels":[{"name":"P2"},{"name":"cut-list"}]},
                {"number":103,"title":"Open P2","labels":[{"name":"P2"}]},
                {"number":104,"title":"Open P1","labels":[{"name":"P1"},{"name":"P2"}]}
            ]"#.into()),
            (Some("pr"), Some("list")) => Ok(r#"[{"number":10,"title":"fix: one","body":"Changelog: One","closingIssuesReferences":[]}]"#.into()),
            (Some("pr"), Some("view")) => Ok(r#"{"number":9,"title":"fix: old","body":"Changelog: Old","closingIssuesReferences":[{"number":55}]}"#.into()),
            _ => Err(format!("unexpected gh args: {args:?}")),
        }
    };
    let known = fetch_known_issues("NeoTech/Camcraft", &cut_list, &mut gh).expect("known");
    assert_eq!(
        known,
        vec![
            KnownIssue { number: 104, priority: "P1", title: "Open P1".into() },
            KnownIssue { number: 103, priority: "P2", title: "Open P2".into() },
        ]
    );
    let prs = fetch_merged_prs("NeoTech/Camcraft", &[10, 9], &mut gh).expect("prs");
    assert_eq!(prs.get(&10).expect("10").title, "fix: one");
    assert_eq!(prs.get(&9).expect("9").closing_issues, vec![55]);
}

#[test]
fn cli_parser_rejects_bad_version_and_accepts_cut_list() {
    let args: Vec<String> = ["--version", "0.30.0", "--cut-list", "12,#34", "--dry-run"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let parsed = parse(&args).expect("parse");
    assert_eq!(parsed.version, "0.30.0");
    assert!(parsed.dry_run);
    assert_eq!(parsed.cut_list, BTreeSet::from([12, 34]));

    let bad: Vec<String> = ["--version", "0.30"].iter().map(|s| (*s).to_string()).collect();
    assert!(parse(&bad).is_err());
}
