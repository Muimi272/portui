//! App layer unit tests (filter, scroll, command parsing, render snapshots).
//!
//! Run: cargo test

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;

use super::*;

#[test]
fn fuzzy_match_subsequence() {
    assert!(fuzzy_match("git bash", "gb"));
    assert!(fuzzy_match("chrome.exe", "chrome"));
    assert!(fuzzy_match("anything", ""));
    assert!(!fuzzy_match("chrome.exe", "xyz"));
    assert!(!fuzzy_match("abc", "abcd"));
}

#[test]
fn char_widths() {
    assert_eq!(display_width("实时刷新"), 8);
    assert_eq!(display_width("↑/↓"), 3);
    assert_eq!(display_width("─│"), 2);
    assert_eq!(display_width("abc"), 3);
}

#[test]
fn epoch_formatting() {
    assert_eq!(format_epoch(0), "1970-01-01 00:00:00");
    assert_eq!(format_epoch(951_782_400), "2000-02-29 00:00:00");
    assert_eq!(format_epoch(1_700_000_000), "2023-11-14 22:13:20");
}

#[test]
fn filter_and_scroll_bounds() {
    let mut app = App::new();
    app.visible_rows = 5;

    app.command_filter("zzzz-not-exist");
    assert_eq!(app.filtered_indices().len(), 0);
    assert_eq!(app.max_offset(), 0);

    app.command_filter("");
    assert!(app.filter.is_empty());

    app.scroll_down(10_000);
    assert_eq!(app.offset, app.max_offset());

    app.scroll_up(10_000);
    assert_eq!(app.offset, 0);
}

#[test]
fn filters_are_sorted_by_port() {
    let app = App::new();
    let ports: Vec<u32> = app
        .filtered_indices()
        .iter()
        .map(|&i| {
            app.monitor.progress_list[i]
                .port
                .parse::<u32>()
                .unwrap_or(u32::MAX)
        })
        .collect();
    let mut sorted = ports.clone();
    sorted.sort_unstable();
    assert_eq!(ports, sorted);
}

#[test]
fn unknown_pid_reports_error() {
    let mut app = App::new();
    let need_clear = app.command_kill("4294967290");
    assert!(!need_clear);
    assert!(app.message.as_ref().expect("message expected").1);
}

#[test]
fn unknown_command_reports_error() {
    let mut app = App::new();
    assert!(!app.execute_command("hello world"));
    assert!(app.message.as_ref().expect("message expected").1);
}

fn buffer_text(terminal: &Terminal<ratatui::backend::TestBackend>) -> String {
    let buffer = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..buffer.area.height {
        let mut skip = 0usize;
        for x in 0..buffer.area.width {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            let symbol = buffer[(x, y)].symbol();
            text.push_str(symbol);
            // Wide characters take two cells; skip the placeholder cell.
            skip = (display_width(symbol) as usize).saturating_sub(1);
        }
        text.push('\n');
    }
    text
}

#[test]
fn renders_table_with_details() {
    let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(150, 24)).unwrap();
    let mut app = App::new();
    app.mode = Mode::Normal;
    terminal.draw(|frame| app.display(frame)).unwrap();

    let text = buffer_text(&terminal);
    assert!(text.contains("Port Monitor"), "missing title");
    assert!(
        text.contains("PORT") && text.contains("COMMAND"),
        "missing table header"
    );
    assert!(text.contains("auto-refresh"), "missing refresh hint");
    assert!(text.contains("↑/↓ scroll"), "missing scroll hint");
    assert!(text.contains("g <PORT> goto"), "missing goto hint");
    for chinese in ["滚动", "实时刷新", "执行", "取消", "过滤"] {
        assert!(!text.contains(chinese), "UI must be English only");
    }
}

#[test]
fn renders_command_popup() {
    let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(120, 20)).unwrap();
    let mut app = App::new();
    app.mode = Mode::Command;
    app.input = "f chrome".to_string();
    terminal.draw(|frame| app.display(frame)).unwrap();

    let text = buffer_text(&terminal);
    assert!(text.contains("Command"), "missing command popup");
    assert!(text.contains("f chrome"), "missing input text");
    assert!(text.contains("Esc cancel"), "missing popup hint");
}

#[test]
fn renders_on_tiny_terminal() {
    let mut terminal = Terminal::new(ratatui::backend::TestBackend::new(20, 5)).unwrap();
    let mut app = App::new();
    app.mode = Mode::Command;
    terminal.draw(|frame| app.display(frame)).unwrap();
    app.mode = Mode::Normal;
    terminal.draw(|frame| app.display(frame)).unwrap();
}

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn type_str(app: &mut App, s: &str) {
    for c in s.chars() {
        app.handle_key(press(KeyCode::Char(c)));
    }
}

#[test]
fn colon_opens_command_mode_and_executes() {
    let mut app = App::new();
    app.handle_key(press(KeyCode::Char(':')));
    assert_eq!(app.mode, Mode::Command);

    type_str(&mut app, "f zzz-not-exist");
    app.handle_key(press(KeyCode::Enter));
    assert_eq!(app.mode, Mode::Normal);
    assert_eq!(app.filter, "zzz-not-exist");
    assert_eq!(app.filtered_indices().len(), 0);

    // A bare `f` clears the filter.
    app.handle_key(press(KeyCode::Char(':')));
    type_str(&mut app, "f");
    app.handle_key(press(KeyCode::Enter));
    assert!(app.filter.is_empty());
    assert!(!app.filtered_indices().is_empty());
}

#[test]
fn esc_cancels_command_and_empty_enter_does_not_quit() {
    let mut app = App::new();
    app.handle_key(press(KeyCode::Char(':')));
    type_str(&mut app, "k 123");
    app.handle_key(press(KeyCode::Esc));
    assert_eq!(app.mode, Mode::Normal);
    assert!(app.input.is_empty());
    assert!(app.filter.is_empty());

    app.handle_key(press(KeyCode::Char(':')));
    app.handle_key(press(KeyCode::Enter));
    assert!(!app.should_quit, "empty command must not quit");

    app.handle_key(press(KeyCode::Char('q')));
    assert!(app.should_quit);
}

#[test]
fn arrow_keys_scroll_list() {
    let mut app = App::new();
    app.visible_rows = 5;
    assert!(app.max_offset() > 3, "need enough rows to test scrolling");

    for _ in 0..3 {
        app.handle_key(press(KeyCode::Down));
    }
    assert_eq!(app.offset, 3);

    app.handle_key(press(KeyCode::Up));
    assert_eq!(app.offset, 2);

    // Scrolling up past the top must not underflow.
    for _ in 0..100 {
        app.handle_key(press(KeyCode::Up));
    }
    assert_eq!(app.offset, 0);
}

#[test]
fn goto_jumps_to_requested_port() {
    let mut app = App::new();
    app.visible_rows = 5;

    let indices = app.filtered_indices();
    assert!(!indices.is_empty(), "need at least one listening port");

    // Jump to the last port so the offset has to move.
    let target = app.monitor.progress_list[indices[indices.len() - 1]]
        .port
        .clone();
    app.command_goto(&target);
    assert!(!app.message.as_ref().expect("message expected").1);

    let indices = app.filtered_indices();
    let pos = indices
        .iter()
        .position(|&i| app.monitor.progress_list[i].port == target)
        .expect("port must exist in the filtered list");
    assert!(
        pos >= app.offset && pos < app.offset + app.visible_rows,
        "target row must be visible after goto"
    );
    assert!(app.offset <= app.max_offset());
}

#[test]
fn goto_errors() {
    let mut app = App::new();

    app.command_goto("");
    assert!(app.message.as_ref().expect("message expected").1);

    app.command_goto("abc");
    assert!(app.message.as_ref().expect("message expected").1);

    app.command_goto("1");
    assert!(app.message.is_some());
}

#[test]
fn kill_usage_errors() {
    let mut app = App::new();
    assert!(!app.command_kill(""));
    assert!(app.message.as_ref().expect("message expected").1);

    // Port 1 is unlikely to be in use.
    assert!(!app.command_kill("-p 1"));
    assert!(app.message.as_ref().expect("message expected").1);

    assert!(!app.command_kill("-p abc"));
    assert!(app.message.as_ref().expect("message expected").1);
}

#[test]
fn kill_port_flag_accepts_common_forms() {
    let mut app = App::new();
    // Port 1 is unlikely to be in use, so each form should report
    // "No process on port 1" rather than a usage/invalid error.
    for form in ["-p 1", "-p1", "-p=1", "--port 1", "--port=1"] {
        assert!(
            !app.command_kill(form),
            "form {form} should not request redraw"
        );
        let (msg, is_error) = app.message.clone().expect("message expected");
        assert!(is_error, "form {form} should be an error");
        assert!(
            msg.contains("No process on port 1"),
            "form {form} produced unexpected message: {msg}"
        );
    }
}

#[test]
fn kill_rejects_malformed_port_flags() {
    let mut app = App::new();
    // These must not silently fall through to the PID branch.
    for form in ["--port8080", "--portx", "-px", "-p"] {
        assert!(!app.command_kill(form));
        let (msg, is_error) = app.message.clone().expect("message expected");
        assert!(is_error, "form {form} should be an error");
        if form != "-p" {
            assert!(
                msg.contains("Invalid flag"),
                "form {form} should report an invalid flag, got: {msg}"
            );
        }
    }
}
