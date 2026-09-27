use std::{io::stdout, todo};

use crossterm::{
    ExecutableCommand,
    event::{
        DisableMouseCapture, EnableMouseCapture, Event, EventStream, KeyCode, KeyEvent,
        KeyModifiers, MouseEvent, MouseEventKind,
    },
};
use futures::StreamExt;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout, Position, Spacing},
    symbols::merge::MergeStrategy,
    widgets::{Block, Borders, Paragraph},
};

use crate::{config::Config, dialog::{self, Dialog}, openai::OpenAIClient, toolbox::Toolbox};

pub struct LassoApp {
    running: bool,
    text: String,
    cursor_offset: usize,
    history: Vec<String>,
    scroll_offset: u16,
    tools: Toolbox,
    dialog: Dialog,
    client: OpenAIClient,
}

impl LassoApp {
    pub fn new(tools: Toolbox, config: &Config, client: OpenAIClient) -> Self {
        let dialog: Dialog = Dialog::new(&config.default_model, &config.default_system_prompt, &tools);
        Self {
            running: false,
            text: "".to_owned(),
            cursor_offset: 0,
            history: Vec::new(),
            scroll_offset: 0,
            tools,
            dialog,
            client,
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
                self.history.push(self.text.split_off(0));
                if !self.dialog.extend(&text) {
                    self.history.push("Failed to push text. Dialog is busy.".to_string());
                }
                match self.dialog.send(&self.client).await {
                    Ok(response) => {
                        for item in response.get_response() {
                            self.history.push(item);
                        }
                    },
                    Err(_) => self.history.push("Failed to send to client.".to_string()),
                }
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

    fn draw(&self, frame: &mut Frame) {
        let [fill_area, text_area] = Layout::vertical([Constraint::Fill(1), Constraint::Length(3)])
            .spacing(Spacing::Overlap(1))
            .areas(frame.area());
        let block = Paragraph::new(self.history.join("\n"))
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
        let mut reader = EventStream::new();
        stdout().execute(EnableMouseCapture).map_err(|_| ())?;
        while self.running {
            terminal.draw(|frame| self.draw(frame)).map_err(|_| ())?;
            if let Some(Ok(event)) = reader.next().await {
                self.handle_event(event).await?;
            }
        }
        stdout().execute(DisableMouseCapture).map_err(|_| ())?;
        Ok(())
    }
}
