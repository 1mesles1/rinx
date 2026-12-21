// src/app.rs
use crate::handlers::handle_key_event;
use crate::library::Library;
use crate::ui::render;
use crate::fb2_parser::FB2Parser;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use std::path::PathBuf;
use std::time::Duration;

#[derive(PartialEq)]
pub enum AppState {
    Library,
    Reader,
    Config,
    InputPath,
    InputUrl,
    Scanning,
    Bookmarks,
}

pub struct App {
    pub state: AppState,
    pub library: Library,
    pub parser: FB2Parser,
    pub filename: PathBuf,
    pub lines: Vec<String>,
    pub scroll: usize,
    pub should_quit: bool,
    pub width: u16,
    pub width_cache: u16,
    pub toc_index: usize,
    pub show_info: bool,
    pub show_toc: bool,
    pub toc: Vec<(String, usize)>,
    pub show_help: bool,
    pub search_query: String,
    pub input_buffer: String,
    pub search_results: Vec<usize>,
    pub current_search_idx: usize,
    pub is_searching: bool,
    pub config_index: usize,
    pub library_results: Vec<PathBuf>,
    pub library_index: usize,
    pub sort_mode: crate::library::SortMode,
    pub search_library_query: String,
    pub library_state: ratatui::widgets::ListState,
    pub show_footnote: bool,
    pub current_footnote_scroll: usize,
    pub current_footnote_text: String,
    pub current_footnote_list: Vec<usize>,
    pub footnote_wrapped_lines: Vec<String>,
    pub footnote_visible_height: usize,
    pub current_footnote_number: Option<usize>,
    pub tts: crate::tts::TtsState,
}

impl App {
    pub fn new(
        state: AppState,
        mut library: Library,
        parser: FB2Parser,
        filename: PathBuf,
        scroll: usize,
    ) -> Self {
    let mut tts = crate::tts::TtsState::new();
    tts.export_fmt_idx = if library.export_format == "mp3" { 1 } else { 0 };
    if library.tts_voice.is_none() {
        if let Some(first) = tts.available_voices.first() {
            library.tts_voice = Some(first.path.clone());
        }
    }

        Self {
            state,
            library,
            parser,
            filename,
            lines: Vec::new(),
            scroll,
            should_quit: false,
            width: 70,
            width_cache: 0,
            toc_index: 0,
            show_info: false,
            show_toc: false,
            toc: Vec::new(),
            show_help: false,
            search_query: String::new(),
            input_buffer: String::new(),
            search_results: Vec::new(),
            current_search_idx: 0,
            is_searching: false,
            config_index: 0,
            library_results: Vec::new(),
            library_index: 0,
            sort_mode: crate::library::SortMode::Title,
            search_library_query: String::new(),
            library_state: ratatui::widgets::ListState::default(),
            show_footnote: false,
            current_footnote_scroll: 0,
            current_footnote_text: String::new(),
            current_footnote_list: Vec::new(),
            footnote_wrapped_lines: Vec::new(),
            footnote_visible_height: 0,
            current_footnote_number: None,
            tts,
        }
    }

    pub fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>) -> anyhow::Result<()> {
        while !self.should_quit {
if self.tts.active.load(std::sync::atomic::Ordering::SeqCst) {
    let cur = self.tts.current_line.load(std::sync::atomic::Ordering::SeqCst);
    if cur < self.lines.len() {
        let v_height = terminal.size()?.height.saturating_sub(3) as usize;
        if cur < self.scroll || cur >= self.scroll + v_height {
            self.scroll = cur;
        }
    }
}
            terminal.draw(|f| {
                render(f, self);
            })?;

            if crossterm::event::poll(Duration::from_millis(50))? {
                if let crossterm::event::Event::Key(key) = crossterm::event::read()? {
                    if key.kind == crossterm::event::KeyEventKind::Press {
                        handle_key_event(key, self, terminal)?;
                    }
                }
            }
        }
        Ok(())
    }

    pub fn get_popup_border_style(&self) -> ratatui::style::Style {
        ratatui::style::Style::default().fg(self.library.popup_border_color)
    }
}
