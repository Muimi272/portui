use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table},
};
use std::{
    io,
    time::{Duration, Instant},
};

use crate::model::{Monitor, PortStatus, Progress};

/// Auto refresh interval for the port list.
const REFRESH_INTERVAL: Duration = Duration::from_secs(1);
/// Event polling interval.
const TICK: Duration = Duration::from_millis(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Browse the list, scroll with arrow keys.
    Normal,
    /// Command popup, edit a command line.
    Command,
}

pub struct App {
    monitor: Monitor,
    /// Scroll offset (index of the first visible row).
    offset: usize,
    /// Number of visible rows (computed while rendering).
    visible_rows: usize,
    /// Fuzzy filter keyword.
    filter: String,
    /// Command line input buffer.
    input: String,
    mode: Mode,
    /// Status bar message: (text, is_error).
    message: Option<(String, bool)>,
    should_quit: bool,
    last_refresh: Instant,
}

impl App {
    pub fn new() -> Self {
        Self {
            monitor: Monitor::new(),
            offset: 0,
            visible_rows: 10,
            filter: String::new(),
            input: String::new(),
            mode: Mode::Normal,
            message: None,
            should_quit: false,
            last_refresh: Instant::now(),
        }
    }

    /// Enter the alternate screen and run the event loop, restoring the
    /// terminal on exit.
    pub fn run(&mut self) -> io::Result<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, Hide)?;
        let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

        let result = self.event_loop(&mut terminal);

        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen, Show)?;
        terminal.show_cursor()?;
        result
    }

    fn event_loop(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    ) -> io::Result<()> {
        loop {
            // Refresh port/process data on schedule.
            if self.last_refresh.elapsed() >= REFRESH_INTERVAL {
                self.refresh_now();
            }

            terminal.draw(|frame| self.display(frame))?;

            if event::poll(TICK)? {
                match event::read()? {
                    Event::Key(key) if key.kind != KeyEventKind::Release => {
                        let need_clear = self.handle_key(key);
                        if need_clear {
                            // The model printed to stdout, redraw to avoid leftovers.
                            terminal.clear()?;
                        }
                    }
                    _ => {}
                }
            }

            if self.should_quit {
                return Ok(());
            }
        }
    }

    fn refresh_now(&mut self) {
        self.monitor.update();
        self.last_refresh = Instant::now();
        self.clamp_offset();
    }

    /* ----------------------------- Input ----------------------------- */

    /// Returns true when a full redraw is required.
    fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return false;
        }

        match self.mode {
            Mode::Normal => self.handle_normal_key(key),
            Mode::Command => self.handle_command_key(key),
        }
    }

    fn handle_normal_key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char(':') => {
                self.mode = Mode::Command;
                self.input.clear();
                self.message = None;
            }
            KeyCode::Up => self.scroll_up(1),
            KeyCode::Down => self.scroll_down(1),
            KeyCode::PageUp => self.scroll_up(self.visible_rows.max(1)),
            KeyCode::PageDown => self.scroll_down(self.visible_rows.max(1)),
            KeyCode::Home => self.offset = 0,
            KeyCode::End => self.offset = self.max_offset(),
            _ => {}
        }
        false
    }

    fn handle_command_key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.input.clear();
            }
            KeyCode::Enter => {
                let input = std::mem::take(&mut self.input);
                self.mode = Mode::Normal;
                return self.execute_command(&input);
            }
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Char(c) => self.input.push(c),
            _ => {}
        }
        false
    }

    /// Returns true when a full redraw is required (kill prints to stdout).
    fn execute_command(&mut self, raw: &str) -> bool {
        let cmd = raw.trim();
        if cmd.is_empty() {
            return false;
        }

        let (head, rest) = match cmd.find(char::is_whitespace) {
            Some(pos) => (&cmd[..pos], cmd[pos..].trim()),
            None => (cmd, ""),
        };

        match head {
            "q" | "quit" | "exit" => {
                self.should_quit = true;
                false
            }
            "k" | "kill" => self.command_kill(rest),
            "f" | "filter" | "find" => {
                self.command_filter(rest);
                false
            }
            "g" | "goto" => {
                self.command_goto(rest);
                false
            }
            other => {
                self.set_message(format!("Unknown command: {}", other), true);
                false
            }
        }
    }

    /// Clear the filter, or set a fuzzy filter keyword.
    fn command_filter(&mut self, args: &str) {
        if args.is_empty() {
            self.filter.clear();
            self.offset = 0;
            self.set_message("Filter cleared", false);
        } else {
            self.filter = args.to_string();
            self.offset = 0;
            let matched = self.filtered_indices().len();
            self.set_message(
                format!("Filter \"{}\": {} matches", self.filter, matched),
                matched == 0,
            );
        }
    }

    /// g <PORT>: scroll the list to the first row using that port.
    fn command_goto(&mut self, args: &str) {
        let args = args.trim();
        if args.is_empty() {
            self.set_message("Usage: g <PORT>", true);
            return;
        }

        let port: u32 = match args.parse() {
            Ok(p) => p,
            Err(_) => {
                self.set_message(format!("Invalid port: {}", args), true);
                return;
            }
        };

        let port_str = port.to_string();
        let positions: Vec<usize> = self
            .filtered_indices()
            .iter()
            .enumerate()
            .filter(|&(_, &i)| self.monitor.progress_list[i].port == port_str)
            .map(|(pos, _)| pos)
            .collect();

        let Some(&first) = positions.first() else {
            let msg = if self.filter.trim().is_empty() {
                format!("No process found on port {}", port)
            } else {
                format!("No match for port {} (filter: {})", port, self.filter)
            };
            self.set_message(msg, true);
            return;
        };

        self.offset = first.min(self.max_offset());
        self.set_message(
            format!(
                "Jumped to port {} ({} {})",
                port,
                positions.len(),
                if positions.len() == 1 {
                    "match"
                } else {
                    "matches"
                }
            ),
            false,
        );
    }

    /// k <PID> or k -p <PORT>
    fn command_kill(&mut self, args: &str) -> bool {
        let args = args.trim();
        if args.is_empty() {
            self.set_message("Usage: k <PID> or k -p <PORT>", true);
            return false;
        }

        // Parse `-p PORT`, `-pPORT`, `--port PORT`, `--port=PORT` and
        // `-p=PORT`. A flag-looking argument that yields no port is reported
        // as a bad flag instead of silently falling through to the PID branch.
        let (port_arg, flag_error) = if args == "-p" || args == "--port" {
            (Some(""), None)
        } else if let Some(rest) = args.strip_prefix("--port") {
            match rest.chars().next() {
                None => (Some(""), None),
                Some(c) if c.is_whitespace() || c == '=' => {
                    (Some(rest.trim_start_matches('=').trim()), None)
                }
                // Reject `--port8080`: the long flag requires a separator.
                Some(_) => (None, Some(args)),
            }
        } else if let Some(rest) = args.strip_prefix("-p") {
            match rest.chars().next() {
                None => (Some(""), None),
                Some(c) if c.is_whitespace() || c == '=' => {
                    (Some(rest.trim_start_matches('=').trim()), None)
                }
                Some(c) if c.is_ascii_digit() => (Some(rest), None),
                Some(_) => (None, Some(args)),
            }
        } else {
            (None, None)
        };

        if let Some(bad) = flag_error {
            self.set_message(
                format!(
                    "Invalid flag: {} (expected -p <PORT> or --port <PORT>)",
                    bad
                ),
                true,
            );
            return false;
        }

        // Kill by port.
        if let Some(port_arg) = port_arg {
            if port_arg.is_empty() {
                self.set_message("Usage: k -p <PORT> or k --port <PORT>", true);
                return false;
            }

            let port: u32 = match port_arg.parse() {
                Ok(p) => p,
                Err(_) => {
                    self.set_message(format!("Invalid port: {}", port_arg), true);
                    return false;
                }
            };

            let port_str = port.to_string();
            let mut pids: Vec<u32> = self
                .monitor
                .progress_list
                .iter()
                .filter(|p| p.port == port_str)
                .map(|p| p.pid)
                .collect();
            pids.sort_unstable();
            pids.dedup();

            if pids.is_empty() {
                self.set_message(format!("No process on port {}", port), true);
                return false;
            }

            let results: Vec<_> = pids
                .iter()
                .map(|pid| (*pid, self.monitor.kill(*pid)))
                .collect();
            self.refresh_now();

            let killed: String = results
                .iter()
                .filter_map(|(pid, result)| result.as_ref().ok().map(|_| pid.to_string()))
                .collect::<Vec<_>>()
                .join(", ");
            let failures: Vec<_> = results
                .iter()
                .filter_map(|(_, result)| result.as_ref().err())
                .cloned()
                .collect();
            let message = if failures.is_empty() {
                format!("Killed processes on port {}: {}", port, killed)
            } else {
                format!("Killed [{}]; {}", killed, failures.join("; "))
            };
            self.set_message(message, !failures.is_empty());
            return false;
        }

        // Kill by PID.
        match args.parse::<u32>() {
            Ok(pid) => {
                if !self.monitor.progress_list.iter().any(|p| p.pid == pid) {
                    self.set_message(format!("PID {} not found", pid), true);
                    return false;
                }
                if let Err(error) = self.monitor.kill(pid) {
                    self.set_message(error, true);
                    self.refresh_now();
                    return false;
                }
                self.refresh_now();
                self.set_message(format!("Killed PID {}", pid), false);
                false
            }
            Err(_) => {
                self.set_message("Usage: k <PID> or k -p <PORT>", true);
                false
            }
        }
    }

    fn set_message(&mut self, msg: impl Into<String>, is_error: bool) {
        self.message = Some((msg.into(), is_error));
    }

    /* ----------------------------- Scrolling ----------------------------- */

    fn scroll_up(&mut self, n: usize) {
        self.offset = self.offset.saturating_sub(n);
    }

    fn scroll_down(&mut self, n: usize) {
        self.offset = (self.offset + n).min(self.max_offset());
    }

    fn max_offset(&self) -> usize {
        self.filtered_indices()
            .len()
            .saturating_sub(self.visible_rows.max(1))
    }

    fn clamp_offset(&mut self) {
        self.offset = self.offset.min(self.max_offset());
    }

    /* ----------------------------- Filtering ----------------------------- */

    /// Indices of rows passing the filter, sorted by port / PID / status.
    fn filtered_indices(&self) -> Vec<usize> {
        let needle = self.filter.trim().to_lowercase();

        let mut items: Vec<(u32, u32, String, usize)> = self
            .monitor
            .progress_list
            .iter()
            .enumerate()
            .filter(|(_, p)| needle.is_empty() || fuzzy_match(&haystack(p), &needle))
            .map(|(i, p)| {
                (
                    p.port.parse::<u32>().unwrap_or(u32::MAX),
                    p.pid,
                    format!("{:?}", p.port_status),
                    i,
                )
            })
            .collect();

        items.sort_by(|a, b| (&a.0, a.1, &a.2).cmp(&(&b.0, b.1, &b.2)));
        // Show one row per port / PID / status (IPv4 and IPv6 dual stack).
        items.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1 && a.2 == b.2);

        items.into_iter().map(|(_, _, _, i)| i).collect()
    }

    /* ----------------------------- Rendering ----------------------------- */

    pub fn display(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(3), Constraint::Length(1)])
            .split(area);
        let table_area = chunks[0];
        let status_area = chunks[1];

        // Visible rows = inner height - table header.
        let inner_height = table_area.height.saturating_sub(2) as usize;
        self.visible_rows = inner_height.saturating_sub(1).max(1);
        self.clamp_offset();

        let indices = self.filtered_indices();
        let total = self.monitor.progress_list.len();
        let start = self.offset.min(indices.len());
        let end = (start + self.visible_rows).min(indices.len());

        let rows: Vec<Row> = indices[start..end]
            .iter()
            .map(|&i| Self::build_row(&self.monitor.progress_list[i]))
            .collect();

        let widths = [
            Constraint::Length(6),  // Port
            Constraint::Length(7),  // PID
            Constraint::Length(12), // Status
            Constraint::Fill(3),    // Name
            Constraint::Length(19), // Started
            Constraint::Length(12), // Runtime
            Constraint::Fill(3),    // Executable
            Constraint::Fill(4),    // Command
        ];

        let header = Row::new(vec![
            "PORT",
            "PID",
            "STATUS",
            "NAME",
            "STARTED (UTC)",
            "RUNTIME",
            "EXECUTABLE",
            "COMMAND",
        ])
        .style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        );

        let mut title_spans = vec![
            Span::styled(
                " Port Monitor ",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(
                    "{}-{}/{}",
                    if indices.is_empty() { 0 } else { start + 1 },
                    end,
                    indices.len()
                ),
                Style::default().fg(Color::DarkGray),
            ),
        ];
        if !self.filter.is_empty() {
            title_spans.push(Span::styled(
                format!(" (total {}) ", total),
                Style::default().fg(Color::DarkGray),
            ));
        }
        let title_left = Line::from(title_spans);

        let title_right = Line::from(Span::styled(
            format!(" auto-refresh {:.0}s ", REFRESH_INTERVAL.as_secs_f64()),
            Style::default().fg(Color::DarkGray),
        ))
        .alignment(Alignment::Right);

        let mut bottom_spans = Vec::new();
        if !self.filter.is_empty() {
            bottom_spans.push(Span::styled(
                format!(" filter: {} ({} rows) ", self.filter, indices.len()),
                Style::default().fg(Color::Yellow),
            ));
        }
        bottom_spans.push(Span::styled(
            " ↑/↓ scroll · : command · q quit ",
            Style::default().fg(Color::DarkGray),
        ));
        let title_bottom = Line::from(bottom_spans);

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .title(title_left)
            .title_top(title_right)
            .title_bottom(title_bottom);

        let table = Table::new(rows, widths)
            .header(header)
            .block(block)
            .column_spacing(1);

        frame.render_widget(table, table_area);

        // Empty list hint.
        if indices.is_empty() {
            let text = if self.filter.trim().is_empty() {
                "Scanning ports…".to_string()
            } else {
                format!("No port matches \"{}\"", self.filter)
            };
            let inner = Rect {
                x: table_area.x + 1,
                y: table_area.y + 1,
                width: table_area.width.saturating_sub(2),
                height: table_area.height.saturating_sub(2),
            };
            frame.render_widget(
                Paragraph::new(text)
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(Color::DarkGray)),
                inner,
            );
        }

        self.render_status_bar(frame, status_area);

        if self.mode == Mode::Command {
            self.display_command_popup(frame);
        }
    }

    fn build_row(p: &Progress) -> Row<'static> {
        let (status_text, status_color) = status_text(&p.port_status);
        Row::new(vec![
            Cell::from(p.port.clone()).style(Style::default().fg(Color::Cyan)),
            Cell::from(p.pid.to_string()),
            Cell::from(status_text.to_string()).style(Style::default().fg(status_color)),
            Cell::from(p.progress_name.clone()),
            Cell::from(format_start_time(&p.start_time)),
            Cell::from(p.runtime.clone()).style(Style::default().fg(Color::DarkGray)),
            Cell::from(p.excutable_file.clone()).style(Style::default().fg(Color::DarkGray)),
            Cell::from(p.command.clone()),
        ])
    }

    fn render_status_bar(&self, frame: &mut Frame, area: Rect) {
        let mut spans: Vec<Span> = Vec::new();

        if let Some((msg, is_error)) = &self.message {
            let style = Style::default()
                .fg(if *is_error { Color::Red } else { Color::Green })
                .add_modifier(Modifier::BOLD);
            spans.push(Span::styled(format!(" {} ", msg), style));
            spans.push(Span::styled("│", Style::default().fg(Color::DarkGray)));
        }

        if self.mode == Mode::Command {
            spans.push(Span::styled(
                " COMMAND ",
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::raw(
                " Enter run · Esc cancel · k <PID> · k -p <PORT> · f <keyword> · g <PORT>",
            ));
        } else {
            spans.push(Span::raw(
                " Enter run command · f <keyword> filter · f clear filter · k <PID> / k -p <PORT> kill · g <PORT> goto",
            ));
        }

        frame.render_widget(
            Paragraph::new(Line::from(spans))
                .style(Style::default().fg(Color::Gray))
                .block(Block::default()),
            area,
        );
    }

    /// Bottom command input popup.
    pub fn display_command_popup(&self, frame: &mut Frame) {
        let popup_area = Self::centered_rect(60, 3, frame.area());

        frame.render_widget(Clear, popup_area);

        let text = Line::from(vec![
            Span::styled(
                ":",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(self.input.as_str()),
        ]);

        let popup = Paragraph::new(text).block(
            Block::default()
                .title(Span::styled(
                    " Command ",
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ))
                .title_bottom(
                    Line::from(Span::styled(
                        " Enter run · Esc cancel ",
                        Style::default().fg(Color::DarkGray),
                    ))
                    .alignment(Alignment::Right),
                )
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow)),
        );

        frame.render_widget(popup, popup_area);

        // Keep the cursor at the end of the input.
        let cursor_x = popup_area.x + 2 + display_width(&self.input);
        let cursor_y = popup_area.y + 1;
        let max_x = popup_area.right().saturating_sub(2);
        frame.set_cursor_position((cursor_x.min(max_x), cursor_y));
    }

    fn centered_rect(percent_x: u16, height: u16, r: Rect) -> Rect {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(height),
                Constraint::Fill(1),
            ])
            .split(r);

        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ])
            .split(vertical[1])[1]
    }
}

/* ----------------------------- Helpers ----------------------------- */

/// Port status -> (display text, color).
fn status_text(status: &PortStatus) -> (&str, Color) {
    match status {
        PortStatus::Listening => ("LISTEN", Color::Green),
        PortStatus::Established => ("ESTABLISHED", Color::Cyan),
        PortStatus::TimeWait => ("TIME_WAIT", Color::DarkGray),
        PortStatus::CloseWait => ("CLOSE_WAIT", Color::Yellow),
        PortStatus::Udp => ("UDP", Color::Magenta),
        PortStatus::Other(other) => (other.as_str(), Color::Gray),
    }
}

/// Text of one row that participates in fuzzy matching.
fn haystack(p: &Progress) -> String {
    format!(
        "{} {} {:?} {} {} {}",
        p.port, p.pid, p.port_status, p.progress_name, p.excutable_file, p.command
    )
    .to_lowercase()
}

/// Ordered subsequence fuzzy match ("gb" matches "git bash").
fn fuzzy_match(haystack_lower: &str, needle_lower: &str) -> bool {
    let mut hay = haystack_lower.chars();
    for n in needle_lower.chars() {
        loop {
            match hay.next() {
                Some(h) if h == n => break,
                Some(_) => continue,
                None => return false,
            }
        }
    }
    true
}

/// Simple display width (CJK / full-width chars count as 2).
fn display_width(s: &str) -> u16 {
    s.chars().map(char_width).sum()
}

fn char_width(c: char) -> u16 {
    match c as u32 {
        0x1100..=0x115F
        | 0x2E80..=0x303E
        | 0x3041..=0x33FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xA000..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE6F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F
        | 0x1F900..=0x1F9FF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

/// sysinfo start_time is a unix timestamp (seconds); render it as UTC.
fn format_start_time(raw: &str) -> String {
    match raw.parse::<u64>() {
        Ok(secs) if secs > 0 => format_epoch(secs),
        _ => "-".to_string(),
    }
}

fn format_epoch(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let (y, mo, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, mo, d, h, m, s)
}

/// Howard Hinnant days -> (year, month, day) algorithm
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests;
