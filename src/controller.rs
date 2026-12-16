use ratatui::{
    prelude::*,
    widgets::canvas::{self, Circle, Line as CanvasLine, Rectangle},
};

use crate::gamepad::Gamepad;

const CANVAS_WIDTH: f64 = 63.0;
const CANVAS_HEIGHT: f64 = 36.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControllerModel {
    PlayStation1,
    PlayStation2,
    PlayStation3,
    PlayStation4,
    PlayStation5,
    Xbox360,
    Xbox,
    #[default]
    Standard,
}

impl ControllerModel {
    pub fn detect(name: &str, vendor_id: Option<u16>, product_id: Option<u16>) -> Self {
        const SONY: u16 = 0x054c;
        const MICROSOFT: u16 = 0x045e;

        if vendor_id == Some(SONY) {
            match product_id {
                Some(0x0ce6 | 0x0df2) => return Self::PlayStation5,
                Some(0x05c4 | 0x09cc | 0x0ba0) => return Self::PlayStation4,
                Some(0x0268) => return Self::PlayStation3,
                Some(0x0cda) => return Self::PlayStation1,
                _ => {}
            }
        }

        if vendor_id == Some(MICROSOFT) {
            return match product_id {
                Some(0x028e | 0x028f | 0x0719) => Self::Xbox360,
                _ => Self::Xbox,
            };
        }

        let name = name.to_ascii_lowercase();
        let has = |needle: &str| name.contains(needle);

        if has("dualsense") || has("playstation 5") || has("ps5") {
            return Self::PlayStation5;
        }
        if has("dualshock 4")
            || has("dualshock4")
            || has("ds4")
            || has("playstation 4")
            || has("playstation(r)4")
            || has("ps4")
            || (vendor_id == Some(SONY) && has("wireless controller"))
        {
            return Self::PlayStation4;
        }
        if has("dualshock 3")
            || has("dualshock3")
            || has("sixaxis")
            || has("playstation 3")
            || has("playstation(r)3")
            || has("ps3")
        {
            return Self::PlayStation3;
        }
        if has("dualshock 2")
            || has("dualshock2")
            || has("playstation 2")
            || has("playstation(r)2")
            || has("ps2")
        {
            return Self::PlayStation2;
        }
        if has("dualshock")
            || has("playstation")
            || has("ps1")
            || has("psx")
            || has("playstation classic")
        {
            return Self::PlayStation1;
        }
        if has("xbox 360") || has("xbox360") || has("x-box 360") {
            return Self::Xbox360;
        }
        if has("xbox") || has("x-box") || has("xinput") {
            return Self::Xbox;
        }

        Self::Standard
    }

    /// Cycles forward through every model.
    pub fn next(self) -> Self {
        match self {
            Self::PlayStation1 => Self::PlayStation2,
            Self::PlayStation2 => Self::PlayStation3,
            Self::PlayStation3 => Self::PlayStation4,
            Self::PlayStation4 => Self::PlayStation5,
            Self::PlayStation5 => Self::Xbox360,
            Self::Xbox360 => Self::Xbox,
            Self::Xbox => Self::Standard,
            Self::Standard => Self::PlayStation1,
        }
    }

    /// Cycles backwards through every model.
    pub fn prev(self) -> Self {
        match self {
            Self::PlayStation1 => Self::Standard,
            Self::PlayStation2 => Self::PlayStation1,
            Self::PlayStation3 => Self::PlayStation2,
            Self::PlayStation4 => Self::PlayStation3,
            Self::PlayStation5 => Self::PlayStation4,
            Self::Xbox360 => Self::PlayStation5,
            Self::Xbox => Self::Xbox360,
            Self::Standard => Self::Xbox,
        }
    }

    /// Stable identifier used in the user configuration file.
    pub fn key(self) -> &'static str {
        match self {
            Self::PlayStation1 => "ps1",
            Self::PlayStation2 => "ps2",
            Self::PlayStation3 => "ps3",
            Self::PlayStation4 => "ps4",
            Self::PlayStation5 => "ps5",
            Self::Xbox360 => "xbox360",
            Self::Xbox => "xbox",
            Self::Standard => "standard",
        }
    }

    /// Parses a model identifier saved in the configuration file.
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "ps1" => Some(Self::PlayStation1),
            "ps2" => Some(Self::PlayStation2),
            "ps3" => Some(Self::PlayStation3),
            "ps4" => Some(Self::PlayStation4),
            "ps5" => Some(Self::PlayStation5),
            "xbox360" => Some(Self::Xbox360),
            "xbox" => Some(Self::Xbox),
            "standard" => Some(Self::Standard),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::PlayStation1 => "PlayStation 1",
            Self::PlayStation2 => "PlayStation 2 (DualShock 2)",
            Self::PlayStation3 => "PlayStation 3 (DualShock 3)",
            Self::PlayStation4 => "PlayStation 4 (DualShock 4)",
            Self::PlayStation5 => "PlayStation 5 (DualSense)",
            Self::Xbox360 => "Xbox 360",
            Self::Xbox => "Xbox One / Series",
            Self::Standard => "Standard gamepad",
        }
    }
}

pub fn paint(gamepad: &Gamepad, ctx: &mut canvas::Context, area: Rect) {
    let mut art = Art::new(ctx, gamepad, area);

    match gamepad.model {
        ControllerModel::PlayStation1 => art.playstation1(),
        ControllerModel::PlayStation2 => art.playstation2(),
        ControllerModel::PlayStation3 => art.playstation3(),
        ControllerModel::PlayStation4 => art.playstation4(),
        ControllerModel::PlayStation5 => art.playstation5(),
        ControllerModel::Xbox360 => art.xbox360(),
        ControllerModel::Xbox => art.xbox(),
        ControllerModel::Standard => art.standard(),
    }
}

struct Art<'a, 'b> {
    ctx: &'a mut canvas::Context<'b>,
    gamepad: &'a Gamepad,
    cell_w: f64,
    cell_h: f64,
}

impl<'a, 'b> Art<'a, 'b> {
    fn new(ctx: &'a mut canvas::Context<'b>, gamepad: &'a Gamepad, area: Rect) -> Self {
        let columns = f64::from(area.width.saturating_sub(1).max(1));
        let rows = f64::from(area.height.saturating_sub(1).max(1));
        Self {
            ctx,
            gamepad,
            cell_w: CANVAS_WIDTH / columns,
            cell_h: CANVAS_HEIGHT / rows,
        }
    }

    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, color: Color) {
        self.ctx.draw(&CanvasLine::new(x1, y1, x2, y2, color));
    }

    fn polyline(&mut self, points: &[(f64, f64)], color: Color) {
        for pair in points.windows(2) {
            self.line(pair[0].0, pair[0].1, pair[1].0, pair[1].1, color);
        }
    }

    fn closed_polyline(&mut self, points: &[(f64, f64)], color: Color) {
        self.polyline(points, color);
        if let (Some(first), Some(last)) = (points.first(), points.last()) {
            self.line(last.0, last.1, first.0, first.1, color);
        }
    }

    fn rectangle(&mut self, x: f64, y: f64, width: f64, height: f64, color: Color) {
        self.ctx.draw(&Rectangle::new(x, y, width, height, color));
    }

    fn pill(&mut self, cx: f64, cy: f64, width: f64, height: f64, down: bool) {
        self.rectangle(
            cx - width / 2.0,
            cy - height / 2.0,
            width,
            height,
            active(down),
        );
    }

    fn fill_rectangle(&mut self, x: f64, y: f64, width: f64, height: f64, color: Color) {
        let steps = ((height / 0.3).ceil() as usize).max(1);
        for step in 0..steps {
            let row = y + (step as f64 + 0.5) * height / steps as f64;
            self.line(x, row, x + width, row, color);
        }
    }

    fn circle(&mut self, x: f64, y: f64, radius: f64, color: Color) {
        self.ctx.draw(&Circle::new(x, y, radius, color));
    }

    fn fill_circle(&mut self, x: f64, y: f64, radius: f64, color: Color) {
        let steps = ((radius * 8.0).ceil() as usize).max(1);
        for step in 0..=steps {
            let row = y - radius + 2.0 * radius * step as f64 / steps as f64;
            let half = (radius * radius - (row - y) * (row - y)).max(0.0).sqrt();
            if half > 0.05 {
                self.line(x - half, row, x + half, row, color);
            }
        }
    }

    fn text(&mut self, x: f64, y: f64, text: &str, color: Color, bold: bool) {
        let mut style = Style::default().fg(color);
        if bold {
            style = style.add_modifier(Modifier::BOLD);
        }
        self.ctx
            .print(x, y, Line::from(Span::styled(text.to_owned(), style)));
    }

    fn text_center(&mut self, cx: f64, cy: f64, text: &str, color: Color, bold: bool) {
        let width = text.chars().count() as f64 * self.cell_w;
        self.text(cx - width / 2.0, cy + self.cell_h / 2.0, text, color, bold);
    }

    /// Draw the body outline traced from a reference image of the real controller.
    fn body(&mut self, outline: &[(f64, f64)], color: Color) {
        self.closed_polyline(outline, color);
    }

    /// Bumpers and triggers peek out behind the top edge of the body. They are
    /// drawn as detached shapes so they stay visible instead of overlapping
    /// the shell or the face buttons.
    fn shoulders(&mut self, xbox: bool, label_x: f64) {
        for side in [-1.0, 1.0] {
            let right = side > 0.0;
            let (bumper_label, trigger_label) = match (xbox, right) {
                (false, false) => ("L1", "L2"),
                (false, true) => ("R1", "R2"),
                (true, false) => ("LB", "LT"),
                (true, true) => ("RB", "RT"),
            };
            let bumper_down = if right {
                self.gamepad.buttons.right_trigger
            } else {
                self.gamepad.buttons.left_trigger
            };
            let trigger_down = if right {
                self.gamepad.buttons.right_trigger2
            } else {
                self.gamepad.buttons.left_trigger2
            };

            let x = side * label_x;

            // Bumper: wide rounded bar just above the body.
            let bumper = rounded_rect(x, 16.15, 8.5, 1.5, 0.7);
            self.closed_polyline(&bumper, shoulder_color(bumper_down));
            self.text_center(x, 16.15, bumper_label, label_color(bumper_down), false);

            // Trigger: narrower tab sitting directly behind the bumper.
            let trigger_x = x;
            let (tw, th, ty) = (5.6, 1.9, 18.5);
            let trigger = [
                (trigger_x - tw / 2.0, ty - th / 2.0),
                (trigger_x + tw / 2.0, ty - th / 2.0),
                (trigger_x + tw * 0.34, ty + th / 2.0),
                (trigger_x - tw * 0.34, ty + th / 2.0),
            ];
            self.closed_polyline(&trigger, shoulder_color(trigger_down));
            self.text_center(
                trigger_x,
                ty,
                trigger_label,
                label_color(trigger_down),
                false,
            );
        }
    }

    fn d_pad(&mut self, cx: f64, cy: f64, half: f64, arm: f64) {
        let up = self.gamepad.buttons.d_pad_up;
        let down = self.gamepad.buttons.d_pad_down;
        let left = self.gamepad.buttons.d_pad_left;
        let right = self.gamepad.buttons.d_pad_right;

        self.circle(cx, cy, half + 0.8, Color::DarkGray);

        if up {
            self.fill_rectangle(cx - arm, cy + arm, 2.0 * arm, half - arm, Color::Yellow);
        }
        if down {
            self.fill_rectangle(cx - arm, cy - half, 2.0 * arm, half - arm, Color::Yellow);
        }
        if left {
            self.fill_rectangle(cx - half, cy - arm, half - arm, 2.0 * arm, Color::Yellow);
        }
        if right {
            self.fill_rectangle(cx + arm, cy - arm, half - arm, 2.0 * arm, Color::Yellow);
        }

        let cross = [
            (cx - arm, cy + half),
            (cx + arm, cy + half),
            (cx + arm, cy + arm),
            (cx + half, cy + arm),
            (cx + half, cy - arm),
            (cx + arm, cy - arm),
            (cx + arm, cy - half),
            (cx - arm, cy - half),
            (cx - arm, cy - arm),
            (cx - half, cy - arm),
            (cx - half, cy + arm),
            (cx - arm, cy + arm),
        ];
        self.closed_polyline(&cross, Color::Gray);
    }

    fn ps_face(&mut self, cx: f64, cy: f64, d: f64, s: f64) {
        let buttons = self.gamepad.buttons;

        let triangle = if buttons.north {
            Color::Yellow
        } else {
            Color::Green
        };
        self.closed_polyline(
            &[
                (cx, cy + d + s * 1.4),
                (cx + s, cy + d - s),
                (cx - s, cy + d - s),
            ],
            triangle,
        );

        let circle = if buttons.east {
            Color::Yellow
        } else {
            Color::Red
        };
        self.circle(cx + d, cy, s, circle);

        let cross = if buttons.south {
            Color::Yellow
        } else {
            Color::Blue
        };
        let (cross_x, cross_y) = (cx, cy - d);
        self.line(
            cross_x - s * 0.9,
            cross_y - s * 0.9,
            cross_x + s * 0.9,
            cross_y + s * 0.9,
            cross,
        );
        self.line(
            cross_x - s * 0.9,
            cross_y + s * 0.9,
            cross_x + s * 0.9,
            cross_y - s * 0.9,
            cross,
        );

        let square = if buttons.west {
            Color::Yellow
        } else {
            Color::Magenta
        };
        let square_x = cx - d;
        self.closed_polyline(
            &[
                (square_x - s, cy - s),
                (square_x + s, cy - s),
                (square_x + s, cy + s),
                (square_x - s, cy + s),
            ],
            square,
        );
    }

    fn xbox_face(&mut self, cx: f64, cy: f64, d: f64, radius: f64) {
        let buttons = self.gamepad.buttons;

        let face = [
            (0.0, d, "Y", Color::Yellow, buttons.north),
            (d, 0.0, "B", Color::Red, buttons.east),
            (0.0, -d, "A", Color::Green, buttons.south),
            (-d, 0.0, "X", Color::Blue, buttons.west),
        ];
        for (dx, dy, letter, color, down) in face {
            let ring = if down { Color::Yellow } else { color };
            let ink = if down { Color::White } else { color };
            self.circle(cx + dx, cy + dy, radius, ring);
            self.text_center(cx + dx, cy + dy, letter, ink, true);
        }
    }

    fn stick(&mut self, cx: f64, cy: f64, left: bool) {
        self.stick_sized(cx, cy, left, 3.5);
    }

    fn stick_sized(&mut self, cx: f64, cy: f64, left: bool, radius: f64) {
        let (x, y, clicked) = if left {
            (
                self.gamepad.axises.left_stick_x,
                self.gamepad.axises.left_stick_y,
                self.gamepad.buttons.left_thumb,
            )
        } else {
            (
                self.gamepad.axises.right_stick_x,
                self.gamepad.axises.right_stick_y,
                self.gamepad.buttons.right_thumb,
            )
        };

        self.circle(cx, cy, radius, Color::DarkGray);

        let (nx, ny, len) = stick_vector(x, y);
        let travel = radius * 0.55;
        let cap = radius * 0.43;
        let dx = travel * nx;
        let dy = travel * ny;
        let color = if clicked {
            Color::Yellow
        } else if len > 0.0 {
            Color::Cyan
        } else {
            Color::White
        };
        self.circle(cx + dx, cy + dy, cap, color);
        self.fill_circle(cx + dx, cy + dy, cap * 0.63, color);
    }

    fn ps_button(&mut self, x: f64, y: f64) {
        let down = self.gamepad.buttons.mode;
        self.circle(
            x,
            y,
            1.6,
            if down {
                Color::Yellow
            } else {
                Color::LightBlue
            },
        );
        self.text_center(
            x,
            y,
            "PS",
            if down {
                Color::Yellow
            } else {
                Color::LightBlue
            },
            true,
        );
    }

    fn guide_button(&mut self, x: f64, y: f64, ring: Option<Color>, label: &str) {
        let down = self.gamepad.buttons.mode;
        if let Some(color) = ring {
            self.circle(x, y, 2.6, if down { Color::Yellow } else { color });
        }
        self.fill_circle(
            x,
            y,
            1.85,
            if down { Color::Yellow } else { Color::DarkGray },
        );
        self.text_center(
            x,
            y,
            label,
            if down { Color::Black } else { Color::White },
            true,
        );
    }

    fn small_button(&mut self, cx: f64, cy: f64, label: &str, down: bool, label_above: bool) {
        self.pill(cx, cy, 3.2, 1.6, down);
        let gap = 0.8 + self.cell_h * 0.8;
        let label_y = if label_above { cy + gap } else { cy - gap };
        self.text_center(cx, label_y, label, label_color(down), false);
    }

    /// Draws a pill with its label inside. Falls back to a short label when the
    /// available cells are too narrow, so text never spills over the outline.
    fn labeled_pill(
        &mut self,
        (cx, cy): (f64, f64),
        (width, height): (f64, f64),
        full: &'static str,
        short: &'static str,
        down: bool,
    ) {
        self.pill(cx, cy, width, height, down);
        let usable = width - 0.4;
        let label = if full.chars().count() as f64 * self.cell_w <= usable {
            full
        } else {
            short
        };
        self.text_center(cx, cy, label, label_color(down), false);
    }

    fn touchpad(&mut self, cx: f64, cy: f64, width: f64, height: f64) {
        let outline = rounded_rect(cx, cy, width, height, height * 0.18);
        self.closed_polyline(&outline, Color::Gray);
    }

    fn playstation1(&mut self) {
        self.body(PS3_BODY, Color::Gray);
        self.shoulders(false, 14.5);
        self.d_pad(-13.6, 8.6, 3.2, 1.0);
        self.ps_face(13.5, 8.0, 3.2, 1.3);

        let select = self.gamepad.buttons.select;
        let start = self.gamepad.buttons.start;
        self.small_button(-4.0, 8.1, "SELECT", select, true);
        self.small_button(4.0, 8.1, "START", start, true);
    }

    fn playstation2(&mut self) {
        self.body(PS3_BODY, Color::Gray);
        self.shoulders(false, 14.5);
        self.d_pad(-13.6, 8.6, 3.2, 1.0);
        self.ps_face(13.5, 8.0, 3.2, 1.3);

        let select = self.gamepad.buttons.select;
        let start = self.gamepad.buttons.start;
        self.small_button(-4.0, 8.1, "SELECT", select, true);
        self.small_button(4.0, 8.1, "START", start, true);

        let analog = self.gamepad.buttons.mode;
        self.pill(0.0, 6.4, 3.2, 1.4, analog);
        let analog_label_y = 5.5 - self.cell_h / 2.0;
        self.text_center(0.0, analog_label_y, "ANALOG", label_color(analog), false);
        self.circle(0.0, 2.9, 0.5, active(analog));

        self.stick(-7.15, 3.5, true);
        self.stick(7.15, 3.5, false);
    }

    fn playstation3(&mut self) {
        self.body(PS3_BODY, Color::Gray);
        self.shoulders(false, 14.5);
        self.d_pad(-13.6, 8.6, 3.2, 1.0);
        self.ps_face(13.5, 8.0, 3.2, 1.3);

        let select = self.gamepad.buttons.select;
        let start = self.gamepad.buttons.start;
        self.small_button(-4.0, 8.1, "SELECT", select, true);
        self.small_button(4.0, 8.1, "START", start, true);

        self.ps_button(0.0, 5.1);
        self.stick(-7.15, 3.5, true);
        self.stick(7.15, 3.5, false);
    }

    fn playstation4(&mut self) {
        self.body(PS4_BODY, Color::Gray);
        self.shoulders(false, 14.0);
        self.d_pad(-14.4, 7.0, 3.2, 1.0);
        self.ps_face(14.4, 7.0, 3.5, 1.4);

        self.touchpad(0.0, 9.1, 14.7, 8.0);
        self.line(-4.5, 12.8, 4.5, 12.8, Color::Blue);

        let share = self.gamepad.buttons.select;
        let options = self.gamepad.buttons.start;
        self.labeled_pill((-9.6, 11.6), (3.4, 1.6), "SHARE", "SHR", share);
        self.labeled_pill((9.6, 11.6), (3.4, 1.6), "OPTIONS", "OPT", options);

        self.ps_button(0.0, 0.5);
        self.stick(-7.4, 0.7, true);
        self.stick(7.4, 0.7, false);
    }

    fn playstation5(&mut self) {
        self.body(PS5_BODY, Color::Gray);
        self.shoulders(false, 12.6);
        self.d_pad(-12.6, 9.2, 2.5, 0.8);
        self.ps_face(12.8, 9.4, 2.6, 1.08);

        self.touchpad(0.0, 11.2, 16.0, 6.4);
        self.line(-8.0, 8.0, -8.0, 14.2, Color::Blue);
        self.line(8.0, 8.0, 8.0, 14.2, Color::Blue);

        let create = self.gamepad.buttons.select;
        let options = self.gamepad.buttons.start;
        self.labeled_pill((-10.4, 13.8), (3.4, 1.4), "CREATE", "CRE", create);
        self.labeled_pill((10.4, 13.8), (3.4, 1.4), "OPTIONS", "OPT", options);

        self.pill(0.0, 1.5, 2.4, 1.1, false);
        self.ps_button(0.0, 4.6);
        self.stick_sized(-6.7, 4.6, true, 3.0);
        self.stick_sized(6.7, 4.6, false, 3.0);
    }

    fn xbox360(&mut self) {
        self.body(XBOX360_BODY, Color::Gray);
        self.shoulders(true, 11.0);
        self.stick(-12.5, 6.4, true);
        self.d_pad(-6.7, -1.2, 2.8, 0.85);
        self.xbox_face(12.0, 6.2, 3.0, 1.45);
        self.stick(5.6, -1.0, false);
        self.guide_button(0.0, 9.9, Some(Color::Green), "X");

        let back = self.gamepad.buttons.select;
        let start = self.gamepad.buttons.start;
        self.small_button(-4.9, 8.4, "BACK", back, true);
        self.small_button(4.9, 8.4, "START", start, true);
    }

    fn xbox(&mut self) {
        self.body(XBOX_BODY, Color::Gray);
        self.shoulders(true, 11.3);
        self.stick(-14.1, 6.3, true);
        self.d_pad(-6.6, -1.3, 2.8, 0.85);
        self.xbox_face(12.9, 6.0, 3.2, 1.4);
        self.stick(6.7, -0.9, false);
        self.guide_button(0.0, 10.2, None, "X");

        let view = self.gamepad.buttons.select;
        let menu = self.gamepad.buttons.start;
        self.small_button(-3.7, 6.0, "VIEW", view, true);
        self.small_button(3.7, 6.0, "MENU", menu, true);
        self.labeled_pill((0.0, 3.8), (2.6, 1.3), "SHARE", "SHR", false);
    }

    fn standard(&mut self) {
        self.body(PS4_BODY, Color::Gray);
        self.shoulders(true, 14.0);
        self.d_pad(-14.4, 7.0, 3.2, 1.0);
        self.xbox_face(14.4, 7.0, 3.6, 1.8);

        let select = self.gamepad.buttons.select;
        let start = self.gamepad.buttons.start;
        self.small_button(-4.6, 8.1, "SELECT", select, true);
        self.small_button(4.6, 8.1, "START", start, true);

        self.guide_button(0.0, 5.0, None, "M");
        self.stick(-7.4, 1.0, true);
        self.stick(7.4, 1.0, false);
    }
}

/// Turns raw stick axes into a vector inside the unit disc, ignoring the
/// small jitter that most controllers report while the stick rests in the
/// center. Values outside the [-1, 1] range are clamped to the rim.
fn stick_vector(x: f32, y: f32) -> (f64, f64, f64) {
    let (x, y) = (x as f64, y as f64);
    let len = x.hypot(y);
    if len < 0.08 {
        return (0.0, 0.0, 0.0);
    }
    let magnitude = len.min(1.0);
    let scale = magnitude / len;
    (x * scale, y * scale, magnitude)
}

fn active(pressed: bool) -> Color {
    if pressed {
        Color::Yellow
    } else {
        Color::DarkGray
    }
}

fn label_color(pressed: bool) -> Color {
    if pressed { Color::Yellow } else { Color::Gray }
}

fn shoulder_color(pressed: bool) -> Color {
    if pressed { Color::Yellow } else { Color::Gray }
}

fn rounded_rect(cx: f64, cy: f64, width: f64, height: f64, radius: f64) -> Vec<(f64, f64)> {
    let half_w = width / 2.0;
    let half_h = height / 2.0;
    let r = radius.min(half_w).min(half_h).max(0.0);
    let corners = [
        (half_w - r, half_h - r, 0.0),
        (-(half_w - r), half_h - r, 90.0),
        (-(half_w - r), -(half_h - r), 180.0),
        (half_w - r, -(half_h - r), 270.0),
    ];
    let mut points = Vec::with_capacity(4 * 5);
    for (ox, oy, start) in corners {
        for step in 0..=4 {
            let angle = (start + 22.5 * step as f64).to_radians();
            points.push((cx + ox + r * angle.cos(), cy + oy + r * angle.sin()));
        }
    }
    points
}

// Body silhouettes traced from straight-on reference images, mirrored to be
// perfectly symmetric and smoothed with Chaikin subdivision. Coordinates are in
// canvas units: the top of the shell is at y = 15, y grows upwards.
const PS3_BODY: &[(f64, f64)] = &[
    (-21.80, 7.87),
    (-21.94, 7.33),
    (-22.14, 6.00),
    (-22.41, 3.89),
    (-22.74, 0.99),
    (-23.13, -2.70),
    (-23.41, -5.58),
    (-23.58, -7.63),
    (-23.64, -8.87),
    (-23.59, -9.30),
    (-23.52, -9.71),
    (-23.43, -10.10),
    (-23.32, -10.47),
    (-23.19, -10.83),
    (-23.04, -11.17),
    (-22.87, -11.48),
    (-22.68, -11.77),
    (-22.47, -12.04),
    (-22.25, -12.28),
    (-22.02, -12.50),
    (-21.76, -12.70),
    (-21.50, -12.88),
    (-21.15, -13.02),
    (-20.72, -13.15),
    (-20.21, -13.24),
    (-19.62, -13.31),
    (-19.03, -13.29),
    (-18.45, -13.19),
    (-17.89, -13.00),
    (-17.33, -12.73),
    (-16.80, -12.38),
    (-16.30, -11.96),
    (-15.82, -11.45),
    (-15.38, -10.86),
    (-14.91, -10.13),
    (-14.41, -9.25),
    (-13.89, -8.22),
    (-13.35, -7.05),
    (-12.89, -6.12),
    (-12.52, -5.43),
    (-12.23, -4.98),
    (-12.03, -4.78),
    (-11.80, -4.59),
    (-11.54, -4.42),
    (-11.25, -4.26),
    (-10.93, -4.13),
    (-10.62, -3.93),
    (-10.33, -3.66),
    (-10.05, -3.34),
    (-9.79, -2.95),
    (-9.48, -2.64),
    (-9.12, -2.42),
    (-8.72, -2.29),
    (-8.28, -2.24),
    (-7.77, -2.24),
    (-7.20, -2.31),
    (-6.57, -2.43),
    (-5.87, -2.62),
    (-5.23, -2.68),
    (-4.64, -2.63),
    (-4.12, -2.47),
    (-3.65, -2.19),
    (-3.21, -1.96),
    (-2.80, -1.79),
    (-2.42, -1.67),
    (-2.07, -1.61),
    (-1.57, -1.57),
    (-0.90, -1.55),
    (-0.07, -1.55),
    (0.92, -1.57),
    (1.82, -1.67),
    (2.61, -1.85),
    (3.32, -2.09),
    (3.92, -2.41),
    (4.54, -2.61),
    (5.19, -2.68),
    (5.85, -2.62),
    (6.54, -2.44),
    (7.16, -2.31),
    (7.72, -2.24),
    (8.23, -2.23),
    (8.67, -2.28),
    (9.08, -2.42),
    (9.44, -2.64),
    (9.75, -2.95),
    (10.03, -3.34),
    (10.31, -3.67),
    (10.60, -3.93),
    (10.89, -4.12),
    (11.19, -4.24),
    (11.46, -4.37),
    (11.70, -4.52),
    (11.91, -4.68),
    (12.09, -4.85),
    (12.39, -5.32),
    (12.83, -6.11),
    (13.40, -7.21),
    (14.10, -8.61),
    (14.70, -9.77),
    (15.22, -10.67),
    (15.65, -11.33),
    (15.99, -11.74),
    (16.33, -12.10),
    (16.67, -12.41),
    (17.02, -12.67),
    (17.36, -12.88),
    (17.71, -13.05),
    (18.08, -13.19),
    (18.46, -13.29),
    (18.84, -13.36),
    (19.23, -13.40),
    (19.62, -13.40),
    (20.01, -13.36),
    (20.40, -13.29),
    (20.77, -13.18),
    (21.12, -13.03),
    (21.47, -12.85),
    (21.79, -12.63),
    (22.09, -12.38),
    (22.36, -12.11),
    (22.60, -11.81),
    (22.82, -11.48),
    (23.01, -11.12),
    (23.18, -10.73),
    (23.32, -10.32),
    (23.44, -9.87),
    (23.53, -9.40),
    (23.60, -8.92),
    (23.63, -8.41),
    (23.64, -7.87),
    (23.53, -6.53),
    (23.31, -4.38),
    (22.97, -1.42),
    (22.51, 2.35),
    (22.12, 5.27),
    (21.80, 7.34),
    (21.56, 8.56),
    (21.38, 8.92),
    (21.18, 9.28),
    (20.95, 9.63),
    (20.69, 9.98),
    (20.41, 10.33),
    (19.88, 10.83),
    (19.11, 11.48),
    (18.09, 12.28),
    (16.84, 13.23),
    (15.77, 13.97),
    (14.89, 14.50),
    (14.20, 14.81),
    (13.69, 14.91),
    (13.17, 14.98),
    (12.65, 15.00),
    (12.11, 14.99),
    (11.57, 14.93),
    (11.11, 14.86),
    (10.72, 14.78),
    (10.41, 14.67),
    (10.18, 14.54),
    (9.91, 14.34),
    (9.60, 14.06),
    (9.24, 13.71),
    (8.85, 13.28),
    (8.46, 12.93),
    (8.07, 12.64),
    (7.69, 12.43),
    (7.30, 12.30),
    (6.31, 12.19),
    (4.70, 12.10),
    (2.47, 12.05),
    (-0.36, 12.03),
    (-2.70, 12.03),
    (-4.52, 12.07),
    (-5.85, 12.15),
    (-6.67, 12.25),
    (-7.40, 12.45),
    (-8.06, 12.75),
    (-8.64, 13.15),
    (-9.14, 13.64),
    (-9.57, 14.04),
    (-9.93, 14.35),
    (-10.22, 14.56),
    (-10.44, 14.67),
    (-10.80, 14.77),
    (-11.29, 14.84),
    (-11.93, 14.90),
    (-12.70, 14.93),
    (-13.39, 14.91),
    (-13.99, 14.85),
    (-14.50, 14.75),
    (-14.92, 14.59),
    (-15.47, 14.29),
    (-16.16, 13.84),
    (-16.99, 13.25),
    (-17.95, 12.50),
    (-18.75, 11.87),
    (-19.39, 11.33),
    (-19.87, 10.91),
    (-20.19, 10.59),
    (-20.49, 10.26),
    (-20.77, 9.92),
    (-21.02, 9.58),
    (-21.24, 9.22),
    (-21.45, 8.81),
    (-21.63, 8.36),
];

const PS4_BODY: &[(f64, f64)] = &[
    (-19.57, 10.02),
    (-19.84, 9.36),
    (-20.12, 8.51),
    (-20.44, 7.47),
    (-20.77, 6.24),
    (-21.14, 4.82),
    (-21.50, 3.10),
    (-21.87, 1.07),
    (-22.24, -1.25),
    (-22.61, -3.87),
    (-22.89, -5.94),
    (-23.06, -7.47),
    (-23.14, -8.44),
    (-23.12, -8.85),
    (-23.08, -9.26),
    (-23.01, -9.64),
    (-22.91, -10.01),
    (-22.79, -10.36),
    (-22.64, -10.71),
    (-22.47, -11.04),
    (-22.26, -11.37),
    (-22.03, -11.68),
    (-21.78, -11.98),
    (-21.50, -12.26),
    (-21.21, -12.51),
    (-20.89, -12.74),
    (-20.56, -12.95),
    (-20.22, -13.12),
    (-19.86, -13.28),
    (-19.49, -13.40),
    (-19.11, -13.49),
    (-18.73, -13.56),
    (-18.34, -13.59),
    (-17.94, -13.60),
    (-17.55, -13.58),
    (-17.18, -13.53),
    (-16.81, -13.46),
    (-16.45, -13.35),
    (-16.10, -13.22),
    (-15.77, -13.07),
    (-15.45, -12.88),
    (-15.14, -12.67),
    (-14.83, -12.41),
    (-14.52, -12.10),
    (-14.22, -11.73),
    (-13.92, -11.31),
    (-13.56, -10.64),
    (-13.15, -9.72),
    (-12.69, -8.56),
    (-12.17, -7.15),
    (-11.74, -6.02),
    (-11.38, -5.19),
    (-11.11, -4.64),
    (-10.92, -4.38),
    (-10.54, -4.21),
    (-9.98, -4.14),
    (-9.23, -4.15),
    (-8.29, -4.25),
    (-7.34, -4.26),
    (-6.36, -4.17),
    (-5.37, -3.99),
    (-4.36, -3.71),
    (-3.21, -3.51),
    (-1.94, -3.38),
    (-0.55, -3.31),
    (0.98, -3.32),
    (2.36, -3.39),
    (3.60, -3.53),
    (4.70, -3.74),
    (5.66, -4.01),
    (6.60, -4.19),
    (7.52, -4.27),
    (8.42, -4.26),
    (9.31, -4.15),
    (10.01, -4.13),
    (10.55, -4.19),
    (10.91, -4.34),
    (11.10, -4.58),
    (11.39, -5.16),
    (11.79, -6.08),
    (12.30, -7.34),
    (12.92, -8.94),
    (13.46, -10.22),
    (13.92, -11.19),
    (14.30, -11.84),
    (14.60, -12.17),
    (14.92, -12.47),
    (15.26, -12.73),
    (15.62, -12.96),
    (16.00, -13.15),
    (16.39, -13.31),
    (16.80, -13.43),
    (17.23, -13.52),
    (17.68, -13.57),
    (18.12, -13.59),
    (18.56, -13.56),
    (19.00, -13.50),
    (19.44, -13.40),
    (19.85, -13.27),
    (20.26, -13.10),
    (20.65, -12.89),
    (21.02, -12.65),
    (21.36, -12.38),
    (21.68, -12.09),
    (21.97, -11.77),
    (22.23, -11.43),
    (22.46, -11.06),
    (22.65, -10.67),
    (22.82, -10.26),
    (22.96, -9.82),
    (23.06, -9.34),
    (23.12, -8.82),
    (23.14, -8.27),
    (23.13, -7.68),
    (23.07, -6.86),
    (22.97, -5.81),
    (22.82, -4.53),
    (22.63, -3.02),
    (22.41, -1.53),
    (22.17, -0.06),
    (21.90, 1.39),
    (21.61, 2.82),
    (21.28, 4.25),
    (20.91, 5.68),
    (20.49, 7.10),
    (20.04, 8.53),
    (19.60, 9.76),
    (19.16, 10.81),
    (18.73, 11.68),
    (18.30, 12.35),
    (17.90, 12.93),
    (17.53, 13.41),
    (17.18, 13.80),
    (16.86, 14.09),
    (16.45, 14.34),
    (15.95, 14.55),
    (15.36, 14.73),
    (14.69, 14.86),
    (14.10, 14.95),
    (13.60, 15.00),
    (13.18, 15.00),
    (12.84, 14.95),
    (12.47, 14.85),
    (12.07, 14.71),
    (11.64, 14.53),
    (11.17, 14.30),
    (10.75, 14.12),
    (10.37, 13.98),
    (10.03, 13.88),
    (9.74, 13.82),
    (8.38, 13.78),
    (5.95, 13.75),
    (2.45, 13.73),
    (-2.11, 13.73),
    (-5.62, 13.74),
    (-8.08, 13.76),
    (-9.48, 13.80),
    (-9.84, 13.85),
    (-10.24, 13.95),
    (-10.69, 14.11),
    (-11.19, 14.31),
    (-11.74, 14.56),
    (-12.27, 14.75),
    (-12.79, 14.89),
    (-13.29, 14.97),
    (-13.78, 15.00),
    (-14.24, 15.00),
    (-14.66, 14.97),
    (-15.06, 14.91),
    (-15.42, 14.83),
    (-15.76, 14.73),
    (-16.07, 14.61),
    (-16.35, 14.47),
    (-16.61, 14.31),
    (-16.94, 14.00),
    (-17.34, 13.54),
    (-17.81, 12.93),
    (-18.35, 12.16),
    (-18.83, 11.41),
    (-19.23, 10.70),
];

const PS5_BODY: &[(f64, f64)] = &[
    (-17.68, 11.07),
    (-17.99, 10.42),
    (-18.30, 9.69),
    (-18.60, 8.88),
    (-18.90, 7.99),
    (-19.20, 7.02),
    (-19.48, 6.06),
    (-19.72, 5.09),
    (-19.94, 4.13),
    (-20.13, 3.18),
    (-20.30, 2.15),
    (-20.47, 1.07),
    (-20.62, -0.09),
    (-20.76, -1.30),
    (-20.87, -2.42),
    (-20.94, -3.45),
    (-20.99, -4.39),
    (-21.00, -5.23),
    (-20.99, -6.04),
    (-20.96, -6.83),
    (-20.90, -7.59),
    (-20.83, -8.32),
    (-20.73, -8.96),
    (-20.62, -9.52),
    (-20.48, -9.99),
    (-20.33, -10.38),
    (-20.15, -10.74),
    (-19.93, -11.06),
    (-19.69, -11.36),
    (-19.41, -11.63),
    (-19.02, -11.91),
    (-18.51, -12.19),
    (-17.89, -12.47),
    (-17.16, -12.77),
    (-16.56, -12.98),
    (-16.10, -13.13),
    (-15.78, -13.20),
    (-15.59, -13.20),
    (-15.41, -13.17),
    (-15.24, -13.12),
    (-15.07, -13.05),
    (-14.92, -12.96),
    (-14.73, -12.79),
    (-14.52, -12.52),
    (-14.29, -12.18),
    (-14.04, -11.75),
    (-13.66, -10.94),
    (-13.15, -9.76),
    (-12.53, -8.19),
    (-11.78, -6.25),
    (-11.15, -4.72),
    (-10.64, -3.61),
    (-10.25, -2.92),
    (-9.97, -2.64),
    (-9.68, -2.41),
    (-9.35, -2.23),
    (-9.00, -2.09),
    (-8.62, -1.99),
    (-7.26, -1.93),
    (-4.93, -1.90),
    (-1.62, -1.91),
    (2.66, -1.94),
    (5.94, -2.01),
    (8.20, -2.10),
    (9.46, -2.22),
    (9.71, -2.36),
    (9.95, -2.53),
    (10.17, -2.74),
    (10.38, -2.97),
    (10.57, -3.24),
    (10.90, -3.90),
    (11.35, -4.97),
    (11.93, -6.44),
    (12.64, -8.31),
    (13.24, -9.82),
    (13.73, -10.98),
    (14.12, -11.78),
    (14.40, -12.23),
    (14.66, -12.59),
    (14.91, -12.86),
    (15.15, -13.03),
    (15.37, -13.11),
    (15.62, -13.16),
    (15.90, -13.16),
    (16.20, -13.12),
    (16.54, -13.04),
    (16.92, -12.93),
    (17.35, -12.77),
    (17.83, -12.57),
    (18.36, -12.32),
    (18.82, -12.08),
    (19.21, -11.82),
    (19.54, -11.56),
    (19.80, -11.30),
    (20.04, -10.98),
    (20.25, -10.60),
    (20.44, -10.16),
    (20.60, -9.67),
    (20.74, -9.08),
    (20.85, -8.38),
    (20.94, -7.58),
    (21.00, -6.68),
    (20.99, -5.48),
    (20.92, -3.97),
    (20.77, -2.17),
    (20.55, -0.06),
    (20.33, 1.76),
    (20.11, 3.30),
    (19.89, 4.55),
    (19.67, 5.51),
    (19.42, 6.45),
    (19.15, 7.37),
    (18.87, 8.26),
    (18.56, 9.13),
    (18.26, 9.92),
    (17.96, 10.61),
    (17.67, 11.21),
    (17.38, 11.73),
    (17.08, 12.19),
    (16.77, 12.60),
    (16.45, 12.96),
    (16.10, 13.27),
    (15.73, 13.56),
    (15.31, 13.81),
    (14.86, 14.04),
    (14.37, 14.24),
    (13.76, 14.42),
    (13.02, 14.57),
    (12.16, 14.71),
    (11.18, 14.83),
    (9.23, 14.91),
    (6.32, 14.97),
    (2.44, 15.00),
    (-2.40, 15.00),
    (-6.34, 14.95),
    (-9.36, 14.86),
    (-11.47, 14.73),
    (-12.68, 14.54),
    (-13.68, 14.35),
    (-14.48, 14.14),
    (-15.09, 13.93),
    (-15.49, 13.70),
    (-15.86, 13.44),
    (-16.20, 13.17),
    (-16.51, 12.87),
    (-16.80, 12.54),
    (-17.08, 12.13),
    (-17.38, 11.64),
];

const XBOX_BODY: &[(f64, f64)] = &[
    (-17.53, 9.13),
    (-17.74, 8.63),
    (-17.98, 7.97),
    (-18.25, 7.15),
    (-18.55, 6.17),
    (-18.87, 5.03),
    (-19.19, 3.88),
    (-19.48, 2.73),
    (-19.78, 1.56),
    (-20.05, 0.40),
    (-20.28, -0.69),
    (-20.48, -1.70),
    (-20.64, -2.62),
    (-20.77, -3.47),
    (-20.86, -4.27),
    (-20.94, -5.02),
    (-20.98, -5.72),
    (-21.00, -6.38),
    (-20.99, -7.02),
    (-20.96, -7.64),
    (-20.91, -8.25),
    (-20.84, -8.83),
    (-20.74, -9.40),
    (-20.62, -9.94),
    (-20.48, -10.46),
    (-20.32, -10.95),
    (-20.14, -11.39),
    (-19.95, -11.76),
    (-19.75, -12.06),
    (-19.53, -12.31),
    (-19.27, -12.52),
    (-18.98, -12.68),
    (-18.64, -12.81),
    (-18.26, -12.90),
    (-17.75, -12.96),
    (-17.09, -13.00),
    (-16.31, -13.00),
    (-15.38, -12.98),
    (-14.64, -12.94),
    (-14.05, -12.88),
    (-13.64, -12.82),
    (-13.39, -12.73),
    (-13.05, -12.57),
    (-12.58, -12.32),
    (-12.01, -11.99),
    (-11.33, -11.58),
    (-10.50, -11.19),
    (-9.53, -10.82),
    (-8.42, -10.47),
    (-7.17, -10.14),
    (-5.96, -9.88),
    (-4.80, -9.68),
    (-3.70, -9.56),
    (-2.64, -9.51),
    (-1.42, -9.48),
    (-0.05, -9.49),
    (1.48, -9.53),
    (3.17, -9.61),
    (4.75, -9.75),
    (6.22, -9.95),
    (7.57, -10.23),
    (8.82, -10.56),
    (9.91, -10.91),
    (10.83, -11.28),
    (11.59, -11.65),
    (12.18, -12.03),
    (12.71, -12.35),
    (13.18, -12.59),
    (13.58, -12.76),
    (13.91, -12.85),
    (14.43, -12.92),
    (15.12, -12.96),
    (15.98, -12.97),
    (17.02, -12.96),
    (17.85, -12.92),
    (18.48, -12.87),
    (18.90, -12.79),
    (19.11, -12.69),
    (19.31, -12.57),
    (19.50, -12.43),
    (19.67, -12.26),
    (19.82, -12.08),
    (19.99, -11.77),
    (20.17, -11.34),
    (20.36, -10.80),
    (20.56, -10.13),
    (20.73, -9.43),
    (20.85, -8.69),
    (20.95, -7.91),
    (20.99, -7.09),
    (21.00, -6.24),
    (20.97, -5.37),
    (20.90, -4.46),
    (20.79, -3.52),
    (20.64, -2.50),
    (20.44, -1.39),
    (20.20, -0.19),
    (19.91, 1.09),
    (19.61, 2.34),
    (19.30, 3.56),
    (18.98, 4.75),
    (18.66, 5.91),
    (18.36, 6.91),
    (18.10, 7.75),
    (17.86, 8.43),
    (17.65, 8.94),
    (17.36, 9.50),
    (17.00, 10.10),
    (16.57, 10.75),
    (16.06, 11.43),
    (15.57, 12.04),
    (15.09, 12.56),
    (14.64, 13.01),
    (14.20, 13.37),
    (13.73, 13.70),
    (13.26, 13.99),
    (12.76, 14.24),
    (12.23, 14.45),
    (11.71, 14.63),
    (11.19, 14.78),
    (10.67, 14.89),
    (10.16, 14.97),
    (9.68, 15.00),
    (9.21, 14.99),
    (8.77, 14.93),
    (8.36, 14.82),
    (7.99, 14.67),
    (7.64, 14.48),
    (7.34, 14.26),
    (7.09, 13.99),
    (6.75, 13.82),
    (6.35, 13.75),
    (5.89, 13.77),
    (5.35, 13.90),
    (4.34, 13.99),
    (2.84, 14.04),
    (0.85, 14.06),
    (-1.63, 14.03),
    (-3.55, 13.99),
    (-4.96, 13.93),
    (-5.82, 13.84),
    (-6.14, 13.74),
    (-6.47, 13.74),
    (-6.81, 13.84),
    (-7.15, 14.04),
    (-7.50, 14.35),
    (-7.90, 14.60),
    (-8.34, 14.78),
    (-8.83, 14.90),
    (-9.38, 14.95),
    (-9.92, 14.96),
    (-10.45, 14.92),
    (-10.98, 14.82),
    (-11.52, 14.68),
    (-12.02, 14.52),
    (-12.52, 14.33),
    (-12.98, 14.12),
    (-13.43, 13.89),
    (-13.85, 13.62),
    (-14.26, 13.33),
    (-14.65, 13.00),
    (-15.01, 12.65),
    (-15.39, 12.24),
    (-15.79, 11.78),
    (-16.18, 11.27),
    (-16.59, 10.72),
    (-16.96, 10.17),
    (-17.27, 9.64),
];

const XBOX360_BODY: &[(f64, f64)] = &[
    (-20.27, -3.44),
    (-20.36, -4.52),
    (-20.39, -5.54),
    (-20.36, -6.51),
    (-20.28, -7.42),
    (-20.15, -8.27),
    (-20.01, -8.99),
    (-19.88, -9.58),
    (-19.73, -10.03),
    (-19.57, -10.36),
    (-19.42, -10.67),
    (-19.23, -10.95),
    (-19.04, -11.23),
    (-18.85, -11.48),
    (-18.64, -11.71),
    (-18.41, -11.92),
    (-18.18, -12.11),
    (-17.94, -12.28),
    (-17.68, -12.42),
    (-17.42, -12.55),
    (-17.14, -12.66),
    (-16.85, -12.74),
    (-16.47, -12.79),
    (-16.00, -12.80),
    (-15.45, -12.77),
    (-14.81, -12.70),
    (-13.99, -12.51),
    (-12.98, -12.20),
    (-11.80, -11.77),
    (-10.42, -11.22),
    (-9.01, -10.74),
    (-7.56, -10.33),
    (-6.08, -10.00),
    (-4.56, -9.73),
    (-3.27, -9.52),
    (-2.23, -9.37),
    (-1.43, -9.28),
    (-0.87, -9.24),
    (-0.31, -9.22),
    (0.25, -9.22),
    (0.81, -9.24),
    (1.37, -9.28),
    (2.17, -9.37),
    (3.21, -9.52),
    (4.49, -9.73),
    (6.01, -9.99),
    (7.50, -10.33),
    (8.95, -10.74),
    (10.36, -11.22),
    (11.73, -11.77),
    (12.92, -12.20),
    (13.93, -12.51),
    (14.77, -12.70),
    (15.42, -12.76),
    (16.01, -12.78),
    (16.53, -12.74),
    (16.97, -12.66),
    (17.36, -12.52),
    (17.71, -12.34),
    (18.05, -12.13),
    (18.36, -11.88),
    (18.65, -11.60),
    (18.92, -11.28),
    (19.17, -10.93),
    (19.40, -10.54),
    (19.61, -10.13),
    (19.79, -9.68),
    (19.95, -9.20),
    (20.08, -8.69),
    (20.20, -8.16),
    (20.28, -7.58),
    (20.34, -6.95),
    (20.38, -6.29),
    (20.39, -5.57),
    (20.38, -4.85),
    (20.33, -4.11),
    (20.27, -3.35),
    (20.17, -2.59),
    (20.05, -1.78),
    (19.88, -0.94),
    (19.69, -0.07),
    (19.47, 0.85),
    (19.22, 1.77),
    (18.94, 2.72),
    (18.65, 3.68),
    (18.32, 4.65),
    (18.01, 5.52),
    (17.72, 6.27),
    (17.45, 6.93),
    (17.21, 7.48),
    (16.77, 8.27),
    (16.13, 9.29),
    (15.31, 10.54),
    (14.30, 12.03),
    (13.46, 13.20),
    (12.81, 14.04),
    (12.34, 14.55),
    (12.05, 14.75),
    (11.76, 14.87),
    (11.47, 14.91),
    (11.18, 14.89),
    (10.89, 14.79),
    (10.51, 14.56),
    (10.04, 14.19),
    (9.47, 13.68),
    (8.81, 13.04),
    (8.23, 12.53),
    (7.73, 12.14),
    (7.30, 11.88),
    (6.96, 11.75),
    (6.51, 11.74),
    (5.95, 11.86),
    (5.29, 12.09),
    (4.52, 12.45),
    (3.73, 12.73),
    (2.94, 12.95),
    (2.12, 13.09),
    (1.29, 13.16),
    (0.46, 13.20),
    (-0.37, 13.20),
    (-1.20, 13.17),
    (-2.04, 13.11),
    (-2.82, 12.98),
    (-3.57, 12.78),
    (-4.27, 12.51),
    (-4.92, 12.18),
    (-5.46, 11.92),
    (-5.90, 11.74),
    (-6.22, 11.64),
    (-6.43, 11.62),
    (-6.69, 11.65),
    (-6.98, 11.74),
    (-7.33, 11.88),
    (-7.71, 12.08),
    (-8.14, 12.38),
    (-8.64, 12.79),
    (-9.20, 13.29),
    (-9.81, 13.90),
    (-10.32, 14.37),
    (-10.71, 14.70),
    (-11.00, 14.90),
    (-11.18, 14.96),
    (-11.35, 14.99),
    (-11.53, 15.00),
    (-11.69, 14.99),
    (-11.86, 14.95),
    (-12.05, 14.85),
    (-12.26, 14.70),
    (-12.50, 14.49),
    (-12.77, 14.22),
    (-13.15, 13.76),
    (-13.64, 13.12),
    (-14.25, 12.28),
    (-14.97, 11.25),
    (-15.58, 10.35),
    (-16.08, 9.59),
    (-16.47, 8.96),
    (-16.76, 8.46),
    (-17.08, 7.81),
    (-17.42, 7.00),
    (-17.82, 6.02),
    (-18.25, 4.89),
    (-18.65, 3.73),
    (-19.02, 2.54),
    (-19.36, 1.31),
    (-19.68, 0.06),
    (-19.94, -1.16),
    (-20.14, -2.32),
];

#[cfg(test)]
mod tests {
    use super::{ControllerModel, stick_vector};
    use ratatui::layout::Rect;

    #[test]
    fn detects_playstation_generations() {
        assert_eq!(
            ControllerModel::detect(
                "Sony DualSense Wireless Controller",
                Some(0x054c),
                Some(0x0ce6)
            ),
            ControllerModel::PlayStation5
        );
        assert_eq!(
            ControllerModel::detect("Wireless Controller", Some(0x054c), Some(0x05c4)),
            ControllerModel::PlayStation4
        );
        assert_eq!(
            ControllerModel::detect("Sony PLAYSTATION(R)3 Controller", None, None),
            ControllerModel::PlayStation3
        );
        assert_eq!(
            ControllerModel::detect("DualShock 2 USB Adapter", None, None),
            ControllerModel::PlayStation2
        );
        assert_eq!(
            ControllerModel::detect("PS1 Controller", None, None),
            ControllerModel::PlayStation1
        );
        assert_eq!(
            ControllerModel::detect("PlayStation Classic Controller", Some(0x054c), Some(0x0cda)),
            ControllerModel::PlayStation1
        );
    }

    #[test]
    fn detects_xbox_and_standard_pads() {
        assert_eq!(
            ControllerModel::detect("Microsoft X-Box 360 pad", Some(0x045e), Some(0x028e)),
            ControllerModel::Xbox360
        );
        assert_eq!(
            ControllerModel::detect("Xbox Wireless Controller", Some(0x045e), Some(0x0b12)),
            ControllerModel::Xbox
        );
        assert_eq!(
            ControllerModel::detect("Controller (XInput)", None, None),
            ControllerModel::Xbox
        );
        assert_eq!(
            ControllerModel::detect("8BitDo Pro 2", Some(0x2dc8), None),
            ControllerModel::Standard
        );
        assert_eq!(
            ControllerModel::detect("Generic USB Joystick", None, None),
            ControllerModel::Standard
        );
    }

    #[test]
    fn model_keys_round_trip() {
        let models = [
            ControllerModel::PlayStation1,
            ControllerModel::PlayStation2,
            ControllerModel::PlayStation3,
            ControllerModel::PlayStation4,
            ControllerModel::PlayStation5,
            ControllerModel::Xbox360,
            ControllerModel::Xbox,
            ControllerModel::Standard,
        ];
        for model in models {
            assert_eq!(ControllerModel::from_key(model.key()), Some(model));
            assert_eq!(model.next().prev(), model);
            assert_eq!(model.prev().next(), model);
        }
        assert_eq!(ControllerModel::from_key("unknown"), None);
    }

    #[test]
    fn model_cycle_visits_every_model() {
        let mut model = ControllerModel::Standard;
        for _ in 0..8 {
            model = model.next();
        }
        assert_eq!(model, ControllerModel::Standard);
    }

    #[test]
    fn stick_vector_drops_noise_and_clamps_to_the_rim() {
        assert_eq!(stick_vector(0.0, 0.0), (0.0, 0.0, 0.0));
        assert_eq!(stick_vector(0.05, -0.04), (0.0, 0.0, 0.0));

        let (x, y, magnitude) = stick_vector(1.0, 0.0);
        assert!((x - 1.0).abs() < f64::EPSILON);
        assert_eq!(y, 0.0);
        assert!((magnitude - 1.0).abs() < f64::EPSILON);

        let (x, y, magnitude) = stick_vector(3.0, 4.0);
        assert!((x - 0.6).abs() < 1e-12);
        assert!((y - 0.8).abs() < 1e-12);
        assert!((magnitude - 1.0).abs() < f64::EPSILON);
    }

    fn cyan_centroid(model: ControllerModel, rx: f32, ry: f32, area: Rect) -> (f64, f64) {
        use crate::gamepad::Gamepad;
        use ratatui::{
            buffer::Buffer,
            style::Color,
            symbols::Marker,
            widgets::{Widget, canvas::Canvas},
        };

        let mut pad = Gamepad::default();
        pad.model = model;
        pad.axises.right_stick_x = rx;
        pad.axises.right_stick_y = ry;

        let mut buf = Buffer::empty(area);
        Canvas::default()
            .x_bounds([-31.5, 31.5])
            .y_bounds([-14., 22.])
            .marker(Marker::Braille)
            .paint(|ctx| pad.paint_to_canvas(ctx, area))
            .render(area, &mut buf);

        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        let mut count = 0.0;
        for y in 0..area.height {
            for x in 0..area.width {
                let cell = &buf[(x, y)];
                if cell.fg == Color::Cyan && !cell.symbol().trim().is_empty() {
                    sum_x += f64::from(x);
                    sum_y += f64::from(y);
                    count += 1.0;
                }
            }
        }
        assert!(count > 0.0, "no active right-stick pixels for {model:?}");
        (sum_x / count, sum_y / count)
    }

    #[test]
    fn right_stick_up_renders_above_down_for_every_model() {
        let area = Rect::new(0, 0, 168, 48);
        // The original PlayStation pad had no analog sticks.
        let models = [
            ControllerModel::PlayStation2,
            ControllerModel::PlayStation3,
            ControllerModel::PlayStation4,
            ControllerModel::PlayStation5,
            ControllerModel::Xbox360,
            ControllerModel::Xbox,
            ControllerModel::Standard,
        ];

        for model in models {
            let (_, up) = cyan_centroid(model, 0.0, 1.0, area);
            let (_, partial_up) = cyan_centroid(model, 0.0, 0.3, area);
            let (_, down) = cyan_centroid(model, 0.0, -1.0, area);

            // Screen rows grow downwards: positive RightStickY (up) must end
            // up above the resting center and far above the down position.
            assert!(up + 1.0 < partial_up, "{model:?}: {up} vs {partial_up}");
            assert!(partial_up < down, "{model:?}: {partial_up} vs {down}");
            assert!(up + 2.0 < down, "{model:?}: up={up}, down={down}");
        }
    }

    #[test]
    fn right_stick_horizontal_renders_left_of_right_for_every_model() {
        let area = Rect::new(0, 0, 168, 48);
        // The original PlayStation pad had no analog sticks.
        let models = [
            ControllerModel::PlayStation2,
            ControllerModel::PlayStation3,
            ControllerModel::PlayStation4,
            ControllerModel::PlayStation5,
            ControllerModel::Xbox360,
            ControllerModel::Xbox,
            ControllerModel::Standard,
        ];

        for model in models {
            let (left, _) = cyan_centroid(model, -1.0, 0.0, area);
            let (partial_left, _) = cyan_centroid(model, -0.3, 0.0, area);
            let (right, _) = cyan_centroid(model, 1.0, 0.0, area);
            assert!(
                left + 1.0 < partial_left,
                "{model:?}: {left} vs {partial_left}"
            );
            assert!(partial_left < right, "{model:?}: {partial_left} vs {right}");
        }
    }
}
