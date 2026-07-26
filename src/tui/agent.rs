use std::io;
use crate::quraan::surah::QuranService;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame, Terminal,
};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};

/// A single chat message in the conversation.
#[derive(Clone)]
struct ChatMessage {
    sender: String, // "user" or "assistant"
    content: String,
}

/// Terminal guard: ensures terminal is always restored on drop.
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(std::io::stdout(), LeaveAlternateScreen);
    }
}

/// Run the al-karimah AI agent chat UI.
pub async fn run_agent_ui() -> io::Result<()> {
    if !atty::is(atty::Stream::Stdout) {
        eprintln!("Error: TUI requires a terminal. Please run in an interactive terminal.");
        eprintln!("Hint: If running in VS Code, try opening an external terminal.");
        return Ok(());
    }

    enable_raw_mode()?;
    let _guard = TerminalGuard;

    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut messages: Vec<ChatMessage> = Vec::new();
    let mut input_buffer = String::new();
    let service = QuranService::new();

    // Welcome message with help
    messages.push(ChatMessage {
        sender: "assistant".to_string(),
        content: "Assalamu'alaikum! Saya al-karimah, AI assistant untuk belajar Al-Qur'an.\n\n\
                   Perintah yang tersedia:\n  \
                   surah <nomor>       — Lihat surah\n  \
                   surah <nomor> all   — Lihat semua ayat surah\n  \
                   ayah <surah>:<ayat> — Lihat ayat tertentu\n  \
                   help                — Bantuan\n\n\
                   Ada yang bisa saya bantu?"
            .to_string(),
    });

    let result = run_event_loop(&mut terminal, &mut messages, &mut input_buffer, &service).await;

    terminal.show_cursor()?;
    drop(_guard);
    result
}

/// Main event loop (separated so terminal cleanup is guaranteed).
async fn run_event_loop(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    messages: &mut Vec<ChatMessage>,
    input_buffer: &mut String,
    service: &QuranService,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| draw_ui(f, messages, input_buffer))?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match key.code {
                // Quit: Ctrl+Q or Ctrl+C
                KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,

                // Enter: proses perintah
                KeyCode::Enter => {
                    let trimmed = input_buffer.trim().to_string();
                    if !trimmed.is_empty() {
                        messages.push(ChatMessage {
                            sender: "user".to_string(),
                            content: trimmed.clone(),
                        });
                        input_buffer.clear();

                        // ── Tampilkan loading, redraw, lalu proses ──
                        let loading_msg = ChatMessage {
                            sender: "assistant".to_string(),
                            content: "  ⏳ Sedang mengambil data...".to_string(),
                        };
                        messages.push(loading_msg);
                        terminal.draw(|f| draw_ui(f, messages, input_buffer))?;

                        let reply = process_command(&trimmed, service).await;

                        // Ganti loading dengan jawaban asli
                        messages.pop();
                        messages.push(ChatMessage {
                            sender: "assistant".to_string(),
                            content: reply,
                        });
                    }
                }

                KeyCode::Esc => {
                    input_buffer.clear();
                }

                KeyCode::Backspace => {
                    input_buffer.pop();
                }

                KeyCode::Char(c)
                    if !key.modifiers.intersects(
                        KeyModifiers::CONTROL | KeyModifiers::ALT,
                    ) =>
                {
                    input_buffer.push(c);
                }

                _ => {}
            }
        }
    }

    Ok(())
}

/// Render terminal UI — extracted so it can be called from multiple points.
fn draw_ui(
    f: &mut Frame,
    messages: &[ChatMessage],
    input_buffer: &str,
) {
    let area = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(area);

    // ── Header ──
    let header_text = Line::from(vec![
        Span::raw("  "),
        Span::styled(
            "◆",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(" al-karimah "),
        Span::styled("AI Assistant", Style::default().fg(Color::DarkGray)),
        Span::raw("  "),
        Span::styled("● Online", Style::default().fg(Color::Green)),
    ]);
    let header = Paragraph::new(header_text)
        .style(Style::default().bg(Color::Rgb(25, 25, 40)).fg(Color::White))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        );
    f.render_widget(header, chunks[0]);

    // ── Chat Messages ──
    let available_rows = (chunks[1].height as usize).saturating_sub(2);
    let max_messages = available_rows.saturating_div(3);

    let visible = if messages.len() > max_messages && max_messages > 0 {
        &messages[messages.len() - max_messages..]
    } else {
        messages
    };

    let message_items: Vec<ListItem> = visible
        .iter()
        .flat_map(|msg| {
            let (prefix, prefix_color) = match msg.sender.as_str() {
                "user" => ("  Anda  ", Color::Green),
                _ => ("  al-karimah  ", Color::Cyan),
            };

            let mut lines: Vec<Line> = Vec::new();
            lines.push(Line::from(Span::styled(
                prefix,
                Style::default()
                    .fg(prefix_color)
                    .add_modifier(Modifier::BOLD),
            )));
            for content_line in msg.content.split('\n') {
                lines.push(Line::from(Span::raw(format!("  {}", content_line))));
            }
            lines.push(Line::from(Span::raw("")));

            vec![ListItem::new(Text::from(lines))]
        })
        .collect();

    let messages_widget = List::new(message_items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    f.render_widget(messages_widget, chunks[1]);

    // ── Input Bar ──
    let input_display = if input_buffer.is_empty() {
        "  > ".to_string()
    } else {
        format!("  > {}", input_buffer)
    };
    let input_paragraph = Paragraph::new(input_display)
        .style(Style::default().fg(Color::Yellow))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(" Input ")
                .title_bottom(" Enter: Kirim | Esc: Hapus | ^Q: Keluar "),
        );
    f.render_widget(input_paragraph, chunks[2]);

    // ── Footer spacer ──
    let status = Paragraph::new("")
        .style(Style::default().bg(Color::Rgb(20, 20, 35)));
    f.render_widget(status, chunks[3]);
}

// ── Command Parsing Helpers ──────────────────────────────────────

/// Periksa apakah input adalah perintah bantuan.
fn is_help_command(input: &str) -> bool {
    let lower = input.trim().to_lowercase();
    lower == "help" || lower == "bantuan" || lower == "?"
}

/// Periksa apakah input adalah perintah surah.
fn is_surah_command(input: &str) -> bool {
    let lower = input.trim().to_lowercase();
    lower.starts_with("surah ") || lower.starts_with("surat ")
}

/// Periksa apakah input adalah perintah ayah.
fn is_ayah_command(input: &str) -> bool {
    let lower = input.trim().to_lowercase();
    lower.starts_with("ayah ") || lower.starts_with("ayat ")
}

/// Parse nomor surah (1-114).
fn parse_surah_number(s: &str) -> Option<u32> {
    let n = s.parse::<u32>().ok()?;
    if (1..=114).contains(&n) {
        Some(n)
    } else {
        None
    }
}

/// Parse format ayat: "surah:ayah" atau "surah ayah".
/// Return (surah_num, ayah_num).
fn parse_ayah_format(input: &str) -> (Option<u32>, Option<u32>) {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.is_empty() {
        return (None, None);
    }

    if let Some((s, a)) = parts[0].split_once(':') {
        let sn = parse_surah_number(s);
        let an = a.parse::<u32>().ok().filter(|&n| n >= 1);
        (sn, an)
    } else if parts.len() >= 2 {
        let sn = parse_surah_number(parts[0]);
        let an = parts[1].parse::<u32>().ok().filter(|&n| n >= 1);
        (sn, an)
    } else {
        (None, None)
    }
}

// ── Command Processing ───────────────────────────────────────────

/// Proses perintah user dan return response dari QuranService.
async fn process_command(input: &str, service: &QuranService) -> String {
    let input = input.trim().to_lowercase();

    if is_help_command(&input) {
        return "\
Perintah yang tersedia:
  surah <nomor>          — Lihat info surah beserta ayat-ayatnya
  surah <nomor> all      — Lihat seluruh ayat surah
  ayah <surah>:<ayat>    — Lihat ayat tertentu
  help                   — Tampilkan bantuan ini

Contoh:
  surah 1               — Surah Al-Fatihah
  surah 36 all          — Surah Yasin (lengkap)
  ayah 2:255            — Ayat Kursi

Format nomor surah: 1-114
Format nomor ayat:  1 - (jumlah ayat surah)"
            .to_string();
    }

    if is_surah_command(&input) {
        // Ambil argumen setelah "surah " atau "surat "
        let rest = input
            .strip_prefix("surah ")
            .or_else(|| input.strip_prefix("surat "))
            .unwrap_or("");
        return handle_surah_command(rest, service).await;
    }

    if is_ayah_command(&input) {
        let rest = input
            .strip_prefix("ayah ")
            .or_else(|| input.strip_prefix("ayat "))
            .unwrap_or("");
        return handle_ayah_command(rest, service).await;
    }

    // Perintah tidak dikenal
    format!(
        "Maaf, saya tidak mengerti perintah \"{}\".\nKetik \"help\" untuk melihat daftar perintah yang tersedia.",
        input
    )
}

/// Handle `surah <number> [all]`
async fn handle_surah_command(args: &str, service: &QuranService) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.is_empty() {
        return "Gunakan: surah <nomor> [all]\nContoh: surah 1 atau surah 36 all".to_string();
    }

    let show_all = parts.len() > 1 && parts[1] == "all";

    let surah_num = match parse_surah_number(parts[0]) {
        Some(n) => n,
        None if parts[0].parse::<u32>().is_ok() => {
            return "Nomor surah harus antara 1-114.".to_string();
        }
        None => {
            return "Nomor surah tidak valid. Gunakan angka 1-114.".to_string();
        }
    };

    match service.get_surah(surah_num).await {
        Ok(response) => {
            let data = &response.data;
            let total = data.ayahs.len();

            let max_display = if show_all { total } else { 5.min(total) };
            let ayah_texts: Vec<String> = data.ayahs[..max_display]
                .iter()
                .map(|a| format!("{}. {}", a.number_in_surah, a.text))
                .collect();

            let mut result = format!(
                "=== {} ===\n\
                 English: {}\n\
                 Jumlah Ayat: {}\n",
                data.name, data.english_name, total,
            );

            if !ayah_texts.is_empty() {
                result.push_str(&format!("\n{}", ayah_texts.join("\n")));
            }

            if !show_all && total > 5 {
                result.push_str(&format!(
                    "\n\n... dan {} ayat lainnya.\nKetik \"surah {} all\" untuk melihat semua.",
                    total - 5,
                    surah_num
                ));
            }

            result
        }
        Err(e) => {
            format!("Gagal mengambil data surah {}.\nError: {}", surah_num, e)
        }
    }
}

/// Handle `ayah <surah>:<ayat>` or `ayah <surah> <ayat>`
async fn handle_ayah_command(args: &str, service: &QuranService) -> String {
    let (surah_num, ayah_num) = parse_ayah_format(args);

    let surah = match surah_num {
        Some(n) => n,
        None => return "Format tidak valid. Gunakan: ayah <surah>:<ayat>\nContoh: ayah 2:255".to_string(),
    };

    let ayah = match ayah_num {
        Some(n) => n,
        None => return "Nomor ayat tidak valid. Gunakan angka >= 1.".to_string(),
    };

    match service.get_ayah(surah, ayah).await {
        Ok(response) => {
            let detail = &response.data;
            format!(
                "=== {} : {} ===\n\
                 Surah: {} ({})\n\n\
                 {}\n\n\
                 Ayah ke-{} dari {} ayat.",
                detail.surah.name,
                detail.number_in_surah,
                detail.surah.english_name,
                detail.surah.name,
                detail.text,
                detail.number_in_surah,
                detail.surah.number_of_ayahs,
            )
        }
        Err(e) => {
            format!(
                "Gagal mengambil ayat {}:{}.\nError: {}",
                surah, ayah, e
            )
        }
    }
}

// ── Tests ────────────────────────────────────────────────────────

#[cfg(test)]
#[cfg(feature = "cli")]
mod tests {
    use super::*;

    // ── ChatMessage struct tests ──

    #[test]
    fn test_chat_message_creation_user() {
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: "Assalamu'alaikum!".to_string(),
        };
        assert_eq!(msg.sender, "user");
        assert_eq!(msg.content, "Assalamu'alaikum!");
    }

    #[test]
    fn test_chat_message_creation_assistant() {
        let msg = ChatMessage {
            sender: "assistant".to_string(),
            content: "Ada yang bisa saya bantu?".to_string(),
        };
        assert_eq!(msg.sender, "assistant");
        assert!(msg.content.contains("bantu"));
    }

    #[test]
    fn test_chat_message_empty_content() {
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: String::new(),
        };
        assert_eq!(msg.sender, "user");
        assert!(msg.content.is_empty());
    }

    #[test]
    fn test_chat_message_clone() {
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: "Test clone".to_string(),
        };
        let cloned = msg.clone();
        assert_eq!(msg.sender, cloned.sender);
        assert_eq!(msg.content, cloned.content);
    }

    #[test]
    fn test_chat_message_multi_line() {
        let msg = ChatMessage {
            sender: "assistant".to_string(),
            content: "Line 1\nLine 2\nLine 3".to_string(),
        };
        let lines: Vec<&str> = msg.content.split('\n').collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "Line 1");
        assert_eq!(lines[2], "Line 3");
    }

    #[test]
    fn test_chat_message_long_content() {
        let long = "A".repeat(1000);
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: long.clone(),
        };
        assert_eq!(msg.content.len(), 1000);
        assert_eq!(msg.content, long);
    }

    // ── Command parsing helper tests (production code) ──

    #[test]
    fn test_is_help_command_true() {
        assert!(is_help_command("help"));
        assert!(is_help_command("bantuan"));
        assert!(is_help_command("?"));
        assert!(is_help_command("  help  "));
    }

    #[test]
    fn test_is_help_command_false() {
        assert!(!is_help_command("surah 1"));
        assert!(!is_help_command("ayah 2:255"));
        assert!(!is_help_command(""));
        assert!(!is_help_command("helpful"));
    }

    #[test]
    fn test_is_surah_command_true() {
        assert!(is_surah_command("surah 1"));
        assert!(is_surah_command("surat 1"));
        assert!(is_surah_command("surah 36 all"));
        assert!(is_surah_command("  Surah 1  "));
    }

    #[test]
    fn test_is_surah_command_false() {
        assert!(!is_surah_command("ayah 2:255"));
        assert!(!is_surah_command("help"));
        assert!(!is_surah_command(""));
    }

    #[test]
    fn test_is_ayah_command_true() {
        assert!(is_ayah_command("ayah 2:255"));
        assert!(is_ayah_command("ayat 1:1"));
        assert!(is_ayah_command("  AyAH 1:1  "));
    }

    #[test]
    fn test_is_ayah_command_false() {
        assert!(!is_ayah_command("surah 1"));
        assert!(!is_ayah_command("help"));
        assert!(!is_ayah_command(""));
    }

    #[test]
    fn test_parse_surah_number_valid() {
        assert_eq!(parse_surah_number("1"), Some(1));
        assert_eq!(parse_surah_number("114"), Some(114));
        assert_eq!(parse_surah_number("36"), Some(36));
    }

    #[test]
    fn test_parse_surah_number_invalid() {
        assert_eq!(parse_surah_number("0"), None);
        assert_eq!(parse_surah_number("115"), None);
        assert_eq!(parse_surah_number("abc"), None);
        assert_eq!(parse_surah_number(""), None);
    }

    #[test]
    fn test_parse_ayah_format_colon() {
        let (s, a) = parse_ayah_format("2:255");
        assert_eq!(s, Some(2));
        assert_eq!(a, Some(255));
    }

    #[test]
    fn test_parse_ayah_format_two_parts() {
        let (s, a) = parse_ayah_format("1 1");
        assert_eq!(s, Some(1));
        assert_eq!(a, Some(1));
    }

    #[test]
    fn test_parse_ayah_format_invalid() {
        let (s, a) = parse_ayah_format("abc");
        assert_eq!(s, None);
        assert_eq!(a, None);

        let (s, a) = parse_ayah_format("200:1");
        assert_eq!(s, None);
        assert!(a.is_some());

        let (s, a) = parse_ayah_format("1:0");
        assert!(s.is_some());
        assert_eq!(a, None);
    }

    #[test]
    fn test_parse_ayah_format_empty() {
        let (s, a) = parse_ayah_format("");
        assert_eq!(s, None);
        assert_eq!(a, None);
    }

    // ── Unknown command test ──

    #[test]
    fn test_unknown_command_detection() {
        let input = "apa itu al-quran";
        assert!(!is_surah_command(input));
        assert!(!is_ayah_command(input));
        assert!(!is_help_command(input));
    }

    // ── Adversarial / stress tests ──

    #[test]
    fn test_very_long_input() {
        let long = "x".repeat(10_000);
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: long.clone(),
        };
        assert_eq!(msg.content.len(), 10_000);
    }

    #[test]
    fn test_very_long_with_newlines() {
        let long = (0..2_000)
            .map(|i| format!("line_{}", i))
            .collect::<Vec<_>>()
            .join("\n");
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: long.clone(),
        };
        let lines: Vec<&str> = msg.content.split('\n').collect();
        assert_eq!(lines.len(), 2_000);
        assert_eq!(lines[0], "line_0");
        assert_eq!(lines[1_999], "line_1999");
    }

    #[test]
    fn test_unicode_rtl_content() {
        let arabic = "\u{0627}\u{0644}\u{0633}\u{0644}\u{0627}\u{0645} \u{0639}\u{0644}\u{064A}\u{0643}\u{0645}";
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: arabic.to_string(),
        };
        assert_eq!(msg.content, arabic);
    }

    #[test]
    fn test_unicode_emoji_content() {
        let zwj = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466}";
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: zwj.to_string(),
        };
        assert_eq!(msg.content.chars().count(), 7);
    }

    #[test]
    fn test_message_overflow() {
        let mut messages: Vec<ChatMessage> = Vec::with_capacity(1_000);
        for i in 0..1_000 {
            messages.push(ChatMessage {
                sender: if i % 2 == 0 { "user" } else { "assistant" }.to_string(),
                content: format!("Message number {}", i),
            });
        }
        let available_rows = (40usize).saturating_sub(2);
        let max_messages = available_rows.saturating_div(3);
        let visible = if messages.len() > max_messages && max_messages > 0 {
            &messages[messages.len() - max_messages..]
        } else {
            &messages[..]
        };
        assert_eq!(visible.len(), max_messages);
    }

    #[test]
    fn test_messages_empty_list() {
        let messages: Vec<ChatMessage> = Vec::new();
        assert!(messages.is_empty());
    }

    #[test]
    fn test_special_characters() {
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: "hello\u{0000}world".to_string(),
        };
        assert_eq!(msg.content.len(), 11);

        let ansi = "\x1b[31mRED\x1b[0m";
        let msg2 = ChatMessage {
            sender: "user".to_string(),
            content: ansi.to_string(),
        };
        assert!(msg2.content.contains('\x1b'));
    }

    #[test]
    fn test_unicode_combining_marks() {
        let combined = "a\u{0300}\u{0301}\u{0302}";
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: combined.to_string(),
        };
        assert_eq!(msg.content.chars().count(), 4);
    }

    #[test]
    fn test_capacity_stress() {
        let mut messages: Vec<ChatMessage> = Vec::new();
        for i in 0..10_000 {
            messages.push(ChatMessage {
                sender: "user".to_string(),
                content: format!("Message {}", i),
            });
        }
        assert_eq!(messages.len(), 10_000);
        messages.clear();
        messages.push(ChatMessage {
            sender: "assistant".to_string(),
            content: "After clear".to_string(),
        });
        assert_eq!(messages.len(), 1);
    }

    #[test]
    fn test_input_buffer_mixed_content() {
        let mut buf = String::new();
        let test_chars = ['H', 'e', 'l', '\u{0627}', '\u{1F600}'];
        for &c in &test_chars {
            buf.push(c);
        }
        assert_eq!(buf.chars().count(), 5);
        buf.pop();
        assert_eq!(buf, "Hel\u{0627}");
        buf.clear();
        assert!(buf.is_empty());
    }

    #[test]
    fn test_very_long_unicode() {
        let long_emoji: String = std::iter::repeat('\u{1F600}').take(5_000).collect();
        let msg = ChatMessage {
            sender: "user".to_string(),
            content: long_emoji.clone(),
        };
        assert_eq!(msg.content.chars().count(), 5_000);
    }

    #[test]
    fn test_esc_clears_input() {
        let mut buf = "some text".to_string();
        buf.clear();
        assert!(buf.is_empty());
    }

    #[test]
    fn test_backspace_unicode_handling() {
        let mut buf = "ABCD\u{1F600}".to_string();
        buf.pop();
        assert_eq!(buf, "ABCD");
        buf.clear();
        assert!(buf.is_empty());
        buf.pop(); // no-op
        assert!(buf.is_empty());
    }
}
