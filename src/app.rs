use std::{io::stdout, time::Duration, vec};

use crossterm::{
    ExecutableCommand,
    event::{
        DisableMouseCapture, EnableMouseCapture, Event, EventStream, KeyCode, KeyEvent,
        KeyModifiers, MouseEvent, MouseEventKind,
    },
};
use futures::{StreamExt, TryStreamExt};
use ratatui::{
    DefaultTerminal, Frame, layout::{Constraint, Layout, Position, Spacing}, style::Stylize, symbols::merge::MergeStrategy, text::{Line, Span}, widgets::{Block, Borders, Paragraph},
};
use tokio::task::yield_now;

use crate::{
    config::Config,
    dialog::{Dialog, DialogRunHandle},
    event_stream::PollableEventStream,
    openai::OpenAIClient,
    toolbox::Toolbox,
};

pub struct LassoApp {
    running: bool,
    text: String,
    cursor_offset: usize,
    history: Vec<Line<'static>>,
    scroll_offset: u16,
    dialog_handle: DialogRunHandle,
    dialog_buffer: Vec<Line<'static>>,
}

impl LassoApp {
    pub fn new(tools: Toolbox, config: &Config, client: OpenAIClient) -> Self {
        let dialog_handle: DialogRunHandle = Dialog::new(
            &config.default_model,
            &config.default_system_prompt,
            tools,
            client,
        )
        .start();
        Self {
            running: false,
            text: "".to_owned(),
            cursor_offset: 0,
            history: Vec::new(),
            scroll_offset: 0,
            dialog_handle,
            dialog_buffer: Vec::new(),
        }
    }

    async fn handle_keypress(&mut self, event: KeyEvent) {
        assert!(event.is_press());
        if event.code == KeyCode::Char('c') && event.modifiers.contains(KeyModifiers::CONTROL) {
            self.running = false;
            return;
        }

        match event.code {
            KeyCode::Char(ch) => {
                self.text.insert(self.cursor_offset, ch);
                self.cursor_offset += 1;
            }
            KeyCode::Backspace if self.cursor_offset > 0 => {
                self.cursor_offset -= 1;
                self.text.remove(self.cursor_offset);
            }
            KeyCode::Delete if self.cursor_offset < self.text.len() => {
                self.text.remove(self.cursor_offset);
            }
            KeyCode::Left if self.cursor_offset > 0 => {
                self.cursor_offset -= 1;
            }
            KeyCode::Right if self.cursor_offset < self.text.len() => {
                self.cursor_offset += 1;
            }
            KeyCode::Enter => {
                let text = self.text.split_off(0);
                self.receive_message(Line::raw(text.clone()));
                self.dialog_handle.send(text);
                self.cursor_offset = 0;
            }
            _ => {}
        }
    }

    const fn handle_mouse_event(&mut self, event: MouseEvent) {
        match event.kind {
            MouseEventKind::ScrollDown if self.scroll_offset > 0 => {
                self.scroll_offset -= 1;
            }
            MouseEventKind::ScrollUp if (self.scroll_offset as usize) < self.history.len() => {
                self.scroll_offset += 1;
            }
            _ => {}
        }
    }

    async fn handle_event(&mut self, event: Event) -> Result<(), ()> {
        match event {
            Event::Key(key_event) if key_event.is_press() => self.handle_keypress(key_event).await,
            Event::Mouse(mouse_event) => self.handle_mouse_event(mouse_event),
            _ => {}
        };
        Ok(())
    }

    fn receive_message(&mut self, message: Line<'static>) {
        self.history.push(message);
        if ((self.scroll_offset + 1) as usize) < self.history.len() {
            self.scroll_offset += 1;
        }
        assert!((self.scroll_offset as usize) <= self.history.len());
    }

    fn receive_many_messages<T: IntoIterator<Item = Line<'static>>>(&mut self, messages: T) {
        let old_len = self.history.len();
        self.history.extend(messages);
        let diff = self.history.len() - old_len;
        if self.scroll_offset as usize + diff < self.history.len() {
            self.scroll_offset += diff as u16;
        } else {
            self.scroll_offset = (self.history.len().saturating_sub(1)) as u16;
        }
        assert!((self.scroll_offset as usize) <= self.history.len());
    }

    fn draw(&mut self, frame: &mut Frame) {
        self.dialog_handle.receive(&mut self.dialog_buffer);
        let mut lines: Vec<Line<'static>> = Vec::new();
        lines.append(&mut self.dialog_buffer);
        self.receive_many_messages(lines);
        let [fill_area, text_area] = Layout::vertical([Constraint::Fill(1), Constraint::Length(3)])
            .spacing(Spacing::Overlap(1))
            .areas(frame.area());

        let padding = fill_area
            .height
            .saturating_sub(2 + self.history.len() as u16);
        let mut padded: Vec<Line<'_>> = vec![Line::raw("\n"); padding.into()];
        padded.append(&mut self.history.clone());
        let max_scroll =
            (self.history.len() as u16).saturating_sub(fill_area.height.saturating_sub(2));
        self.scroll_offset = self.scroll_offset.min(max_scroll);

        let block = Paragraph::new(padded)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Lasso")
                    .merge_borders(MergeStrategy::Exact),
            )
            .scroll((self.scroll_offset, 0));
        let text_display = Paragraph::new(self.text.clone()).block(
            Block::default()
                .borders(Borders::ALL)
                .merge_borders(MergeStrategy::Exact),
        );
        frame.render_widget(block, fill_area);
        frame.render_widget(text_display, text_area);
        frame.set_cursor_position(
            text_area.as_position() + Position::new(1 + self.cursor_offset as u16, 1).into(),
        );
    }

    pub async fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), ()> {
        self.running = true;
        let mut reader = PollableEventStream::new(EventStream::new());
        stdout().execute(EnableMouseCapture).map_err(|_| ())?;
        while self.running {
            terminal.draw(|frame| self.draw(frame)).map_err(|_| ())?;
            if let Some(event) = reader.next() {
                self.handle_event(event).await?;
            }
        }
        stdout().execute(DisableMouseCapture).map_err(|_| ())?;
        Ok(())
    }
}
