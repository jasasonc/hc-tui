//! hc-tui only: `[ui] agent_row_status_message` shows the agent's reported
//! status message after its app name in the agent panel rows. Off, every
//! row draws exactly as before.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::agent_rows::agent_row;
use super::agent_tree_fixture::lines;
use super::sidebar_compact::CompactRenderContext;
use super::sidebar_compact_agent_row::{render_compact_agent_row, snapshot_agent_meta};
use super::snapshot::{ClientEndpointId, ClientShellSnapshot};
use crate::chrome::ClientShellConfig;
use hc_proto::terminal::{Status, Terminal};

/// Claude reporting `word` with `msg` on its root record.
fn claude(word: &str, msg: &str) -> Terminal {
    let mut term = crate::sidebar::fixture::agent("t1", word);
    term.status = Some(Status {
        state: word.into(),
        app: "claude-code".into(),
        msg: msg.into(),
        ..Status::default()
    });
    term.labels.insert("herdr.space".into(), "acme-shop".into());
    term
}

fn snapshot(term: Terminal) -> ClientShellSnapshot {
    crate::project::project(
        &crate::sidebar::fixture::view(vec![term], vec![]),
        Some("t1"),
    )
    .snapshot
}

fn shell(status_message: bool, compact: bool) -> ClientShellConfig {
    let mut config = crate::config::Config::default();
    config.ui.agent_row_status_message = status_message;
    config.ui.compact_sidebar = compact;
    ClientShellConfig::from_config(&config, None, None, std::path::PathBuf::new())
}

/// The lines the agent panel row of `t1` draws, `width` wide.
fn panel_lines(
    snapshot: &ClientShellSnapshot,
    shell: &ClientShellConfig,
    width: u16,
) -> Vec<String> {
    let row = agent_row(snapshot, "t1", shell, None).expect("t1 row");
    lines(&row, shell, width)
}

#[test]
fn the_row_carries_the_shown_records_message_else_the_roots() {
    let msg = |term: Terminal| snapshot(term).agents[0].status_msg.clone();
    assert_eq!(
        msg(claude("working", "2 shells still running")).as_deref(),
        Some("2 shells still running")
    );
    // No message, or only blanks: nothing.
    assert_eq!(msg(claude("working", "")), None);
    assert_eq!(msg(claude("working", "  ")), None);
    // Program text is untrusted: controls never reach the screen.
    assert_eq!(
        msg(claude("working", "Fix\x1b[31m the\tparser\n")).as_deref(),
        Some("Fix[31m the parser")
    );
    // A background record wins the row: its own message first, else the
    // root's.
    let mut term = claude("done", "1 shell still running");
    term.records.insert(
        "task-1".into(),
        Status {
            state: "working".into(),
            app: "claude-code".into(),
            title: "Watch the build".into(),
            ..Status::default()
        },
    );
    assert_eq!(msg(term.clone()).as_deref(), Some("1 shell still running"));
    term.records.get_mut("task-1").unwrap().msg = "Polling CI".into();
    assert_eq!(msg(term).as_deref(), Some("Polling CI"));
}

#[test]
fn off_the_rows_are_unchanged() {
    let with_msg = snapshot(claude("working", "2 shells still running"));
    let without = snapshot(claude("working", ""));
    let off = shell(false, false);
    assert_eq!(
        panel_lines(&with_msg, &off, 40),
        panel_lines(&without, &off, 40)
    );
    assert_eq!(panel_lines(&with_msg, &off, 40)[1], "   claude-code");
}

#[test]
fn on_the_message_follows_the_app_name_on_its_line() {
    let on = shell(true, false);
    let snap = snapshot(claude("working", "2 shells still running"));
    let drawn = panel_lines(&snap, &on, 40);
    assert_eq!(drawn.len(), 2, "{drawn:?}");
    assert_eq!(drawn[1], "   claude-code · 2 shells still running");
    // Narrow: truncated on the same line, never an extra one.
    let narrow = panel_lines(&snap, &on, 24);
    assert_eq!(narrow.len(), 2, "{narrow:?}");
    assert!(narrow[1].ends_with('…'), "{narrow:?}");
    assert!(narrow[1].chars().count() <= 24, "{narrow:?}");
    // No message: today's text.
    let plain = panel_lines(&snapshot(claude("working", "")), &on, 40);
    assert_eq!(plain[1], "   claude-code");
}

/// The compact row of `t1`, `width` wide, as text.
fn compact_line(snapshot: &ClientShellSnapshot, shell: &ClientShellConfig, width: u16) -> String {
    let row = agent_row(snapshot, "t1", shell, None).expect("t1 row");
    let meta = snapshot_agent_meta(snapshot, "t1").expect("t1 meta");
    let mut buffer = Buffer::empty(Rect::new(0, 0, width, 1));
    render_compact_agent_row(
        &mut buffer,
        Rect::new(0, 0, width, 1),
        &row,
        &ClientEndpointId::Local,
        meta,
        None,
        false,
        shell,
        CompactRenderContext::empty(),
    );
    (0..width)
        .map(|x| buffer[(x, 0)].symbol())
        .collect::<String>()
}

#[test]
fn compact_rows_end_with_the_message_only_when_on() {
    let snap = snapshot(claude("working", "2 shells still running"));
    let off = compact_line(&snap, &shell(false, true), 48);
    assert_eq!(
        off.trim_end(),
        " acme-shop                                     ●"
    );
    let on = compact_line(&snap, &shell(true, true), 48);
    assert_eq!(
        on.trim_end(),
        " acme-shop · 2 shells still running            ●"
    );
}
