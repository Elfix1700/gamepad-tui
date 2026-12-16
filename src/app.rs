use gilrs::{EventType, GamepadId, Gilrs};
use ratatui::{
    DefaultTerminal,
    crossterm::{
        self,
        event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    },
    prelude::*,
    symbols::Marker,
    text::ToLine,
    widgets::{Block, Clear, Padding, Paragraph, Wrap, canvas::Canvas},
};
use std::{
    collections::HashMap,
    io,
    path::PathBuf,
    time::{Duration, Instant},
};
use tui_widgets::big_text::{BigText, PixelSize};
use uuid::Uuid;

use crate::{controller::ControllerModel, gamepad::Gamepad};

pub struct App {
    gilrs: Gilrs,
    running: bool,
    gamepad: Gamepad,
    model_overrides: HashMap<Uuid, ControllerModel>,
    show_debug_view: bool,
}

fn models_config_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("gamepad-tui").join("models.conf"))
}

fn parse_model_overrides(contents: &str) -> HashMap<Uuid, ControllerModel> {
    let mut overrides = HashMap::new();
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((uuid, key)) = line.split_once('=') else {
            continue;
        };
        let (Ok(uuid), Some(model)) = (
            Uuid::parse_str(uuid.trim()),
            ControllerModel::from_key(key.trim()),
        ) else {
            continue;
        };
        overrides.insert(uuid, model);
    }
    overrides
}

fn format_model_overrides(overrides: &HashMap<Uuid, ControllerModel>) -> String {
    let mut lines: Vec<String> = overrides
        .iter()
        .map(|(uuid, model)| format!("{uuid}={}", model.key()))
        .collect();
    lines.sort();
    if lines.is_empty() {
        String::new()
    } else {
        lines.join("\n") + "\n"
    }
}

fn load_model_overrides() -> HashMap<Uuid, ControllerModel> {
    let Some(path) = models_config_path() else {
        return HashMap::new();
    };
    let Ok(contents) = std::fs::read_to_string(path) else {
        return HashMap::new();
    };
    parse_model_overrides(&contents)
}

fn save_model_overrides(overrides: &HashMap<Uuid, ControllerModel>) {
    let Some(path) = models_config_path() else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    let _ = std::fs::create_dir_all(parent);
    let _ = std::fs::write(path, format_model_overrides(overrides));
}

fn model_for_gamepad(
    pad: &gilrs::Gamepad<'_>,
    overrides: &HashMap<Uuid, ControllerModel>,
) -> ControllerModel {
    if let Some(model) = overrides.get(&Uuid::from_bytes(pad.uuid())) {
        return *model;
    }
    let name = format!("{} {}", pad.name(), pad.os_name());
    ControllerModel::detect(&name, pad.vendor_id(), pad.product_id())
}

impl App {
    pub fn new() -> color_eyre::Result<Self> {
        let gilrs = Gilrs::new().map_err(|err| {
            color_eyre::eyre::eyre!("unable to initialize gamepad support: {err}")
        })?;
        let mut gamepad = Gamepad::default();
        let model_overrides = load_model_overrides();

        if let Some((id, pad)) = gilrs.gamepads().next() {
            gamepad.id = Some(id);
            gamepad.last_seen = Some(Instant::now());
            gamepad.model = model_for_gamepad(&pad, &model_overrides);
        }

        Ok(Self {
            gilrs,
            running: true,
            gamepad,
            model_overrides,
            show_debug_view: false,
        })
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        const REDRAW_INTERVAL: Duration = Duration::from_millis(5); // source: it was revealed to me in a dream
        terminal.draw(|terminal| self.draw(terminal))?;
        let mut draw_instant: Instant = Instant::now();
        let mut dirty = false;

        loop {
            dirty |= self.handle_crossterm_events()?;
            dirty |= self.handle_gamepad_events();

            if !self.running {
                break Ok(());
            }

            if dirty && draw_instant.elapsed() >= REDRAW_INTERVAL {
                terminal.draw(|terminal| self.draw(terminal))?;
                draw_instant = Instant::now();
                dirty = false;
            }
        }
    }

    fn handle_crossterm_events(&mut self) -> io::Result<bool> {
        use crossterm::event::Event as CrosstermEvent;

        let mut changed = false;
        let mut had_event = false;
        loop {
            let timeout = if had_event {
                Duration::ZERO
            } else {
                Duration::from_millis(1)
            };
            if !crossterm::event::poll(timeout)? {
                break;
            }
            had_event = true;
            match crossterm::event::read()? {
                CrosstermEvent::Key(key_event) => changed |= self.handle_key_event(key_event),
                CrosstermEvent::Resize(..) => changed = true,
                _ => {}
            }
            if !self.running {
                break;
            }
        }
        Ok(changed)
    }

    /// Drains every queued gamepad event so a fast axis stream cannot build up
    /// a backlog and make the stick visual lag behind the physical controller.
    fn handle_gamepad_events(&mut self) -> bool {
        let mut changed = false;
        while let Some(gilrs::Event { id, event, .. }) = self.gilrs.next_event() {
            changed |= self.handle_gamepad_event(id, event);
        }
        changed
    }

    fn handle_gamepad_event(&mut self, id: GamepadId, event: EventType) -> bool {
        match event {
            EventType::Disconnected => {
                // A disconnected secondary pad must not wipe the active one.
                if self.gamepad.id != Some(id) {
                    return false;
                }
                self.gamepad.id = None;
                self.gamepad.last_seen = Some(Instant::now());
                self.gamepad.model = ControllerModel::default();
                self.gamepad.clear_inputs();
                true
            }
            EventType::Connected => {
                if self.gamepad.id.is_none() {
                    self.activate_gamepad(id);
                    true
                } else {
                    false
                }
            }
            EventType::ButtonPressed(button, ..) => {
                self.ensure_active_gamepad(id);
                self.gamepad.last_seen = Some(Instant::now());
                self.gamepad.set_button_value(button, true);
                true
            }
            EventType::ButtonReleased(button, ..) => {
                self.ensure_active_gamepad(id);
                self.gamepad.last_seen = Some(Instant::now());
                self.gamepad.set_button_value(button, false);
                true
            }
            EventType::AxisChanged(axis, value, ..) => {
                self.ensure_active_gamepad(id);
                self.gamepad.last_seen = Some(Instant::now());
                self.gamepad.set_axis_value(axis, value);
                true
            }
            _ => false,
        }
    }

    /// Switches the displayed state to `id`, discarding inputs left over from a
    /// different controller and detecting its model once per activation.
    fn activate_gamepad(&mut self, id: GamepadId) {
        let model = {
            let pad = self.gilrs.gamepad(id);
            model_for_gamepad(&pad, &self.model_overrides)
        };
        if self.gamepad.id != Some(id) {
            self.gamepad.clear_inputs();
            self.gamepad.id = Some(id);
            self.gamepad.model = model;
        }
        self.gamepad.last_seen = Some(Instant::now());
    }

    fn ensure_active_gamepad(&mut self, id: GamepadId) {
        if self.gamepad.id != Some(id) {
            self.activate_gamepad(id);
        }
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) -> bool {
        if key_event.kind != KeyEventKind::Press {
            return false;
        };
        match key_event.code {
            KeyCode::Char('q') => {
                self.running = false;
                true
            }
            KeyCode::Char('c') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                self.running = false;
                true
            }
            KeyCode::Char('d') => {
                self.show_debug_view = !self.show_debug_view;
                true
            }
            KeyCode::Char('m') => self.change_model(1),
            KeyCode::Char('M') => self.change_model(-1),
            KeyCode::Char('r') => self.reset_model(),
            #[cfg(debug_assertions)]
            KeyCode::Char('k') => {
                self.gamepad.enter_konami_code();
                true
            }
            _ => false,
        }
    }

    fn change_model(&mut self, direction: i32) -> bool {
        self.gamepad.model = if direction > 0 {
            self.gamepad.model.next()
        } else {
            self.gamepad.model.prev()
        };
        self.persist_model();
        true
    }

    /// Stores the manually selected model for the connected pad, so the same
    /// controller is drawn with that layout on the next run too.
    fn persist_model(&mut self) {
        let Some(id) = self.gamepad.id else {
            return;
        };
        let uuid = Uuid::from_bytes(self.gilrs.gamepad(id).uuid());
        self.model_overrides.insert(uuid, self.gamepad.model);
        save_model_overrides(&self.model_overrides);
    }

    /// Forgets the manual override and goes back to automatic detection.
    fn reset_model(&mut self) -> bool {
        let Some(id) = self.gamepad.id else {
            self.gamepad.model = ControllerModel::default();
            return true;
        };
        let uuid = Uuid::from_bytes(self.gilrs.gamepad(id).uuid());
        if self.model_overrides.remove(&uuid).is_some() {
            save_model_overrides(&self.model_overrides);
        }
        self.gamepad.model = model_for_gamepad(&self.gilrs.gamepad(id), &self.model_overrides);
        true
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(concat!(" ", env!("CARGO_PKG_NAME"), " ").bold());

        let footer: &'static str = " q: quit | m/M: model | r: auto | d: debug ";

        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(footer.to_line().centered())
            .padding(Padding::proportional(1));

        let details_lines = if let Some(id) = self.gamepad.id {
            let gamepad = self.gilrs.gamepad(id);
            let uuid = Uuid::from_bytes(gamepad.uuid());
            let saved = if self.model_overrides.contains_key(&uuid) {
                " (saved)"
            } else {
                ""
            };
            vec![
                Line::from(vec![
                    "Model: ".bold(),
                    format!("{}{saved}", self.gamepad.model.label()).into(),
                ]),
                Line::from(vec!["Name: ".bold(), gamepad.name().to_string().into()]),
                Line::from(vec![
                    "Power info: ".bold(),
                    format!("{:?}", gamepad.power_info()).into(),
                ]),
                Line::from(vec![
                    "Supports force feedback: ".bold(),
                    gamepad.is_ff_supported().to_string().into(),
                ]),
                Line::from(vec![
                    "UUID: ".bold(),
                    Uuid::from_bytes(gamepad.uuid()).to_string().into(),
                ]),
                Line::from(vec![
                    "Product ID: ".bold(),
                    if let Some(product_id) = gamepad.product_id() {
                        format!("0x{:04x}", product_id).into()
                    } else {
                        "N/A".into()
                    },
                ]),
                Line::from(vec![
                    "Vendor ID: ".bold(),
                    if let Some(vendor_id) = gamepad.vendor_id() {
                        format!(" 0x{:04x}", vendor_id).into()
                    } else {
                        " N/A".into()
                    },
                ]),
            ]
        } else if self.gamepad.last_seen.is_some() {
            vec!["No gamepad connected.".into()]
        } else {
            vec!["No gamepad detected.".into()]
        };

        let [top_area, details_area] = block.inner(area).layout(&Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(details_lines.len() as u16),
        ]));
        Paragraph::new(details_lines).render(details_area, buf);

        if self.show_debug_view {
            let debug = format!("{:#?}", self.gamepad);
            Paragraph::new(debug)
                .wrap(Wrap { trim: false })
                .render(top_area, buf);
        } else {
            let mut gamepad_area = top_area.inner(Margin::new(2, 1));
            const GAMEPAD_AREA_ASPECT_RATIO: f32 = 3.5; // source: it was revealed to me in a dream
            let target_height = (gamepad_area.width as f32 / GAMEPAD_AREA_ASPECT_RATIO) as u16;

            if target_height <= gamepad_area.height {
                gamepad_area.y += (gamepad_area.height - target_height) / 2;
                gamepad_area.height = target_height;
            } else {
                let target_width = (gamepad_area.height as f32 * GAMEPAD_AREA_ASPECT_RATIO) as u16;
                gamepad_area.x += (gamepad_area.width - target_width) / 2;
                gamepad_area.width = target_width;
            }

            Canvas::default()
                .x_bounds([-31.5, 31.5])
                .y_bounds([-14., 22.])
                .marker(Marker::Braille)
                .paint(|ctx| self.gamepad.paint_to_canvas(ctx, gamepad_area))
                .render(gamepad_area, buf);

            if self.gamepad.check_if_konami_code_is_entered() {
                let big_text = BigText::builder()
                    .lines(["KONAMI CODE ENTERED!".into()])
                    .pixel_size(PixelSize::Sextant)
                    .block(Block::bordered().padding(Padding::uniform(1)))
                    .style(Style::default().green())
                    .centered()
                    .build();
                let big_text_area = area.centered_vertically(Constraint::Length(7));
                Clear.render(big_text_area, buf);
                big_text.render(big_text_area, buf);
            }
        }

        block.render(area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::{ControllerModel, format_model_overrides, parse_model_overrides};
    use std::collections::HashMap;
    use uuid::Uuid;

    #[test]
    fn model_overrides_round_trip_through_config_format() {
        let empty = HashMap::new();
        assert_eq!(format_model_overrides(&empty), "");

        let uuid = Uuid::from_bytes([7; 16]);
        let mut overrides = HashMap::new();
        overrides.insert(uuid, ControllerModel::Xbox360);

        let contents = format_model_overrides(&overrides);
        assert!(contents.ends_with('\n'));
        assert_eq!(contents, format!("{uuid}=xbox360\n"));
        assert_eq!(parse_model_overrides(&contents), overrides);
    }

    #[test]
    fn model_override_parser_ignores_invalid_lines() {
        let uuid = Uuid::from_bytes([9; 16]);
        let contents = format!(
            "# comment\n\n{bad_uuid}={model}\n{uuid}=xbox360\n{uuid}=not-a-model\n",
            bad_uuid = "not-a-uuid",
            model = "ps5",
        );
        let mut expected = HashMap::new();
        expected.insert(uuid, ControllerModel::Xbox360);
        assert_eq!(parse_model_overrides(&contents), expected);
    }
}
