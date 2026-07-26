pub mod agent;

use std::io;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Style},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Terminal,
};
use crossterm::event::{KeyCode, KeyEvent, Event};
use crossterm::{
    execute,
    terminal::{enable_raw_mode, disable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};

use crate::quraan::surah::QuranService;

pub async fn run_tui() -> io::Result<()> {
    if !atty::is(atty::Stream::Stdout) {
        eprintln!("Error: TUI requires a terminal. Please run in an interactive terminal.");
        eprintln!("Hint: If running in VS Code, try opening an external terminal.");
        return Ok(());
    }

    enable_raw_mode()?;
    let backend = CrosstermBackend::new(std::io::stdout());
    let mut terminal = Terminal::new(backend)?;
    execute!(terminal.backend_mut(), EnterAlternateScreen)?;

    let service = QuranService::new();
    let mut current_surah: u32 = 1;
    let mut current_ayah: u32 = 1;
    let mut surah_list: Vec<(u32, String)> = Vec::new();
    let mut ayah_list: Vec<String> = Vec::new();
    let mut mode = Mode::SurahSelect;
    let mut message = String::new();
    let mut input_buffer = String::new();
    let mut selected_index: usize = 0;

    for i in 1..=114 {
        let surah_name = get_surah_name(i);
        surah_list.push((i, surah_name));
    }

    loop {
        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(0),
                    Constraint::Length(3),
                ])
                .split(f.area());

            let title_text = match mode {
                Mode::SurahSelect => "Pilih Surah (1-114) - Arrow keys untuk navigasi, Enter untuk pilih".to_string(),
                Mode::AyahSelect => format!("Pilih Ayat untuk Surah {} - Arrow keys, Enter untuk pilih", current_surah),
                Mode::ViewAyah => "Baca Ayat - Tekan 'b' untuk kembali, 'r' untuk refresh".to_string(),
                Mode::Error => "Error - Tekan 'b' untuk kembali".to_string(),
                Mode::InputSurah => format!("Masukkan nomor Surah (1-114): {}_", input_buffer),
                Mode::InputAyah  => format!("Masukkan nomor Ayat: {}_", input_buffer),   
            };

            f.render_widget(
                Paragraph::new(title_text)
                    .style(Style::default().fg(ratatui::style::Color::Cyan))
                    .block(Block::default().borders(Borders::ALL)),
                chunks[0],
            );

            match mode {
                Mode::SurahSelect => {
                    let items: Vec<ListItem> = surah_list
                        .iter()
                        .enumerate()
                        .map(|(i, (_, name))| {
                            let style = if i == selected_index {
                                Style::default().fg(ratatui::style::Color::Yellow).add_modifier(ratatui::style::Modifier::REVERSED)
                            } else {
                                Style::default().fg(ratatui::style::Color::White)
                            };
                            ListItem::new(format!("{}. {}", i + 1, name)).style(style)
                        })
                        .collect();
                    f.render_widget(
                        List::new(items).block(Block::default().borders(Borders::ALL).title("Daftar Surah")),
                        chunks[1],
                    );
                }
                Mode::AyahSelect => {
                    let items: Vec<ListItem> = ayah_list
                        .iter()
                        .enumerate()
                        .map(|(i, text)| {
                            let preview = if text.chars().count() > 50 {
                                let mut chars = text.chars();
                                let preview: String = chars.by_ref().take(50).collect();
                                format!("{}...", preview)
                            } else {
                                text.clone()
                            };
                            let style = if i == selected_index {
                                Style::default().fg(ratatui::style::Color::Yellow).add_modifier(ratatui::style::Modifier::REVERSED)
                            } else {
                                Style::default().fg(ratatui::style::Color::White)
                            };
                            ListItem::new(format!("{}. {}", i + 1, preview)).style(style)
                        })
                        .collect();
                    f.render_widget(
                        List::new(items).block(Block::default().borders(Borders::ALL).title("Daftar Ayat")),
                        chunks[1],
                    );
                }
                Mode::ViewAyah | Mode::Error => {
                    f.render_widget(
                        Paragraph::new(message.clone())
                            .style(Style::default().fg(ratatui::style::Color::White))
                            .block(Block::default().borders(Borders::ALL)),
                        chunks[1],
                    );
                }

                
                Mode::InputSurah | Mode::InputAyah => {
    let prompt = match mode {
        Mode::InputSurah => format!("Masukkan nomor Surah (1-114):\n\n  > {}_", input_buffer),
        Mode::InputAyah  => format!("Masukkan nomor Ayat untuk Surah {}:\n\n  > {}_", current_surah, input_buffer),
        _ => unreachable!(),
    };
    f.render_widget(
        Paragraph::new(prompt)
            .style(Style::default().fg(ratatui::style::Color::Yellow))
            .block(Block::default().borders(Borders::ALL).title("Input")),
        chunks[1],
    );

            }

            
            }

            f.render_widget(
                Paragraph::new("q: Quit | Enter: Pilih | b: Kembali | /: Input langsung | Esc: Batal input")
                    .style(Style::default().fg(ratatui::style::Color::DarkGray))
                    .block(Block::default().borders(Borders::ALL)),
                chunks[2],
            );
        })?;

        if let Ok(event) = crossterm::event::read() {
            match (event, &mode) {
                (Event::Key(KeyEvent { code: KeyCode::Up, .. }), Mode::SurahSelect | Mode::AyahSelect) => {
                    if selected_index > 0 {
                        selected_index -= 1;
                    }
                }
                (Event::Key(KeyEvent { code: KeyCode::Down, .. }), Mode::SurahSelect) => {
                    if selected_index < 113 {
                        selected_index += 1;
                    }
                }
                (Event::Key(KeyEvent { code: KeyCode::Down, .. }), Mode::AyahSelect) => {
                    if selected_index < ayah_list.len() - 1 {
                        selected_index += 1;
                    }
                }
                (Event::Key(KeyEvent { code: KeyCode::Enter, .. }), Mode::SurahSelect) => {
                    current_surah = (selected_index + 1) as u32;
                    match service.get_surah(current_surah).await {
                        Ok(response) => {
                            ayah_list = response.data.ayahs.iter().map(|a| a.text.clone()).collect();
                            selected_index = 0;
                            mode = Mode::AyahSelect;
                        }
                        Err(e) => {
                            message = format!("Error: {}", e);
                            mode = Mode::Error;
                        }
                    }
                }
                (Event::Key(KeyEvent { code: KeyCode::Enter, .. }), Mode::AyahSelect) => {
                    current_ayah = (selected_index + 1) as u32;
                    match service.get_ayah(current_surah, current_ayah).await {
                        Ok(response) => {
                            message = format!(
                                "=== {} : {} ===\n{}\n\nSurah: {} ({})",
                                response.data.surah.name,
                                response.data.number_in_surah,
                                response.data.text,
                                response.data.surah.english_name,
                                response.data.surah.name
                            );
                            mode = Mode::ViewAyah;
                        }
                        Err(e) => {
                            message = format!("Error: {}", e);
                            mode = Mode::Error;
                        }
                    }

                    
                }
                (Event::Key(KeyEvent { code: KeyCode::Char('b'), .. }), Mode::AyahSelect | Mode::ViewAyah | Mode::Error) => {
                    mode = Mode::SurahSelect;
                    selected_index = 0;
                    message.clear();
                }

                (Event::Key(KeyEvent { code: KeyCode::Char('/'), .. }), Mode::SurahSelect) => {
    input_buffer.clear();
    mode = Mode::InputSurah;
}

(Event::Key(KeyEvent { code: KeyCode::Char('/'), .. }), Mode::AyahSelect) => {
    input_buffer.clear();
    mode = Mode::InputAyah;
}

(Event::Key(KeyEvent { code: KeyCode::Char(c), .. }), Mode::InputSurah | Mode::InputAyah)
    if c.is_ascii_digit() =>
{
    if input_buffer.len() < 3 {
        input_buffer.push(c);
    }
}

(Event::Key(KeyEvent { code: KeyCode::Backspace, .. }), Mode::InputSurah | Mode::InputAyah) => {
    input_buffer.pop();
}

(Event::Key(KeyEvent { code: KeyCode::Esc, .. }), Mode::InputSurah) => {
    input_buffer.clear();
    mode = Mode::SurahSelect;
}
(Event::Key(KeyEvent { code: KeyCode::Esc, .. }), Mode::InputAyah) => {
    input_buffer.clear();
    mode = Mode::AyahSelect;
}

(Event::Key(KeyEvent { code: KeyCode::Enter, .. }), Mode::InputSurah) => {
    if let Ok(n) = input_buffer.trim().parse::<u32>() {
        if n >= 1 && n <= 114 {
            current_surah = n;
            selected_index = (n - 1) as usize;
            match service.get_surah(current_surah).await {
                Ok(response) => {
                    ayah_list = response.data.ayahs.iter().map(|a| a.text.clone()).collect();
                    selected_index = 0;
                    input_buffer.clear();
                    mode = Mode::AyahSelect;
                }
                Err(e) => {
                    message = format!("Error: {}", e);
                    input_buffer.clear();
                    mode = Mode::Error;
                }
            }
        } else {
            message = "Nomor surah tidak valid (1-114)".to_string();
            input_buffer.clear();
            mode = Mode::Error;
        }
    }
}



(Event::Key(KeyEvent { code: KeyCode::Enter, .. }), Mode::InputAyah) => {
    if let Ok(n) = input_buffer.trim().parse::<u32>() {
        if n >= 1 && n <= ayah_list.len() as u32 {
            current_ayah = n;
            selected_index = (n - 1) as usize;
            match service.get_ayah(current_surah, current_ayah).await {
                Ok(response) => {
                    message = format!(
                        "=== {} : {} ===\n{}\n\nSurah: {} ({})",
                        response.data.surah.name,
                        response.data.number_in_surah,
                        response.data.text,
                        response.data.surah.english_name,
                        response.data.surah.name
                    );
                    input_buffer.clear();
                    mode = Mode::ViewAyah;
                }
                Err(e) => {
                    message = format!("Error: {}", e);
                    input_buffer.clear();
                    mode = Mode::Error;
                }
            }
        } else {
            message = format!("Nomor ayat tidak valid (1-{})", ayah_list.len());
            input_buffer.clear();
            mode = Mode::Error;
        }
    }
}

                (Event::Key(KeyEvent { code: KeyCode::Char('r'), .. }), Mode::ViewAyah | Mode::Error) => {
                    match service.get_ayah(current_surah, current_ayah).await {
                        Ok(response) => {
                            message = format!(
                                "=== {} : {} ===\n{}\n\nSurah: {} ({})",
                                response.data.surah.name,
                                response.data.number_in_surah,
                                response.data.text,
                                response.data.surah.english_name,
                                response.data.surah.name
                            );
                            mode = Mode::ViewAyah;
                        }
                        Err(e) => {
                            message = format!("Error: {}", e);
                            mode = Mode::Error;
                        }
                    }
                }
                (Event::Key(KeyEvent { code: KeyCode::Char('q'), .. }), _) => {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    return Ok(());
}
                _ => {}
            }
        }
    }
}

#[derive(PartialEq)]
enum Mode {
    SurahSelect,
    AyahSelect,
    ViewAyah,
    Error,
    InputSurah,  
    InputAyah, 
}

fn get_surah_name(number: u32) -> String {
    match number {
        1 => "Al-Fatihah".to_string(),
        2 => "Al-Baqarah".to_string(),
        3 => "Ali 'Imran".to_string(),
        4 => "An-Nisa'".to_string(),
        5 => "Al-Ma'idah".to_string(),
        6 => "Al-An'am".to_string(),
        7 => "Al-A'raf".to_string(),
        8 => "Al-Anfal".to_string(),
        9 => "At-Taubah".to_string(),
        10 => "Yunus".to_string(),
        11 => "Hud".to_string(),
        12 => "Yusuf".to_string(),
        13 => "Ar-Ra'd".to_string(),
        14 => "Ibrahim".to_string(),
        15 => "Al-Hijr".to_string(),
        16 => "An-Nahl".to_string(),
        17 => "Al-Isra'".to_string(),
        18 => "Al-Kahf".to_string(),
        19 => "Maryam".to_string(),
        20 => "Ta Ha".to_string(),
        21 => "Al-Anbiya".to_string(),
        22 => "Al-Hajj".to_string(),
        23 => "Al-Mu'minun".to_string(),
        24 => "An-Nur".to_string(),
        25 => "Al-Furqan".to_string(),
        26 => "Asy-Syu'ara'".to_string(),
        27 => "An-Naml".to_string(),
        28 => "Al-Qasas".to_string(),
        29 => "Al-'Ankabut".to_string(),
        30 => "Ar-Rum".to_string(),
        31 => "Luqman".to_string(),
        32 => "As-Sajdah".to_string(),
        33 => "Al-Ahzab".to_string(),
        34 => "Saba'".to_string(),
        35 => "Fatir".to_string(),
        36 => "Ya Sin".to_string(),
        37 => "As-Saffat".to_string(),
        38 => "Sad".to_string(),
        39 => "Az-Zumar".to_string(),
        40 => "Al-Mu'min".to_string(),
        41 => "Fussilat".to_string(),
        42 => "Asy-Syura".to_string(),
        43 => "Az-Zukhruf".to_string(),
        44 => "Ad-Dukhan".to_string(),
        45 => "Al-Jasiyah".to_string(),
        46 => "Al-Ahqaf".to_string(),
        47 => "Muhammad".to_string(),
        48 => "Al-Fath".to_string(),
        49 => "Al-Hujurat".to_string(),
        50 => "Qaf".to_string(),
        51 => "Az-Zariyat".to_string(),
        52 => "At-Tur".to_string(),
        53 => "An-Najm".to_string(),
        54 => "Al-Qamar".to_string(),
        55 => "Ar-Rahman".to_string(),
        56 => "Al-Waqi'ah".to_string(),
        57 => "Al-Hadid".to_string(),
        58 => "Al-Mujadalah".to_string(),
        59 => "Al-Hasyr".to_string(),
        60 => "Al-Mumtahanah".to_string(),
        61 => "As-Saff".to_string(),
        62 => "Al-Jumu'ah".to_string(),
        63 => "Al-Munafiqun".to_string(),
        64 => "At-Taghabun".to_string(),
        65 => "At-Talaq".to_string(),
        66 => "At-Tahrim".to_string(),
        67 => "Al-Mulk".to_string(),
        68 => "Al-Qalam".to_string(),
        69 => "Al-Haqqah".to_string(),
        70 => "Al-Ma'arij".to_string(),
        71 => "Nuh".to_string(),
        72 => "Al-Jinn".to_string(),
        73 => "Al-Muzzammil".to_string(),
        74 => "Al-Muddassir".to_string(),
        75 => "Al-Qiyamah".to_string(),
        76 => "Al-Insan".to_string(),
        77 => "Al-Mursalat".to_string(),
        78 => "An-Naba'".to_string(),
        79 => "An-Nazi'at".to_string(),
        80 => "'Abasa".to_string(),
        81 => "At-Takwir".to_string(),
        82 => "Al-Infitar".to_string(),
        83 => "Al-Mutaffifin".to_string(),
        84 => "Al-Insyiqaq".to_string(),
        85 => "Al-Buruj".to_string(),
        86 => "At-Tariq".to_string(),
        87 => "Al-A'la".to_string(),
        88 => "Al-Gasyiyah".to_string(),
        89 => "Al-Fajr".to_string(),
        90 => "Al-Balad".to_string(),
        91 => "As-Syams".to_string(),
        92 => "Al-Lail".to_string(),
        93 => "Ad-Duha".to_string(),
        94 => "Asy-Syarh".to_string(),
        95 => "At-Tin".to_string(),
        96 => "Al-'Alaq".to_string(),
        97 => "Al-Qadr".to_string(),
        98 => "Al-Bayyinah".to_string(),
        99 => "Az-Zalzalah".to_string(),
        100 => "Al-'Adiyat".to_string(),
        101 => "Al-Qari'ah".to_string(),
        102 => "At-Takathur".to_string(),
        103 => "Al-'Asr".to_string(),
        104 => "Al-Humazah".to_string(),
        105 => "Al-Fil".to_string(),
        106 => "Qurays".to_string(),
        107 => "Al-Ma'un".to_string(),
        108 => "Al-Kautsar".to_string(),
        109 => "Al-Kafirun".to_string(),
        110 => "An-Nasr".to_string(),
        111 => "Al-Lahab".to_string(),
        112 => "Al-Ikhlas".to_string(),
        113 => "Al-Falaq".to_string(),
        114 => "An-Nas".to_string(),
        _ => format!("Surah {}", number),
    }
}