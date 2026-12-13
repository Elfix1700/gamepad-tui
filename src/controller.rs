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

    /// Cycles through every model. Used by the debug-only `m` key so the
    /// drawings can be inspected without owning each physical controller.
    #[cfg(debug_assertions)]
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

    /// Shoulder labels sit above the corners of the body.
    fn shoulders(&mut self, xbox: bool, label_x: f64) {
        for side in [-1.0, 1.0] {
            let right = side > 0.0;
            let bumper_label = match (xbox, right) {
                (false, false) => "L1",
                (false, true) => "R1",
                (true, false) => "LB",
                (true, true) => "RB",
            };
            let trigger_label = match (xbox, right) {
                (false, false) => "L2",
                (false, true) => "R2",
                (true, false) => "LT",
                (true, true) => "RT",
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

            let label_x = side * label_x;
            self.text_center(label_x, 15.6, bumper_label, label_color(bumper_down), false);
            self.text_center(
                label_x,
                17.4,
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

        let travel = radius * 0.4;
        let cap = radius * 0.43;
        let dx = travel * x.clamp(-1.0, 1.0) as f64;
        let dy = travel * y.clamp(-1.0, 1.0) as f64;
        let color = if clicked {
            Color::Yellow
        } else if x.hypot(y) > 0.1 {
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
            self.circle(x, y, 3.0, if down { Color::Yellow } else { color });
        }
        self.fill_circle(
            x,
            y,
            2.1,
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
        let label_y = if label_above { cy + 2.6 } else { cy - 2.6 };
        self.text_center(cx, label_y, label, label_color(down), false);
    }

    fn touchpad(&mut self, cx: f64, cy: f64, width: f64, height: f64) {
        let outline = rounded_rect(cx, cy, width, height, height * 0.18);
        self.closed_polyline(&outline, Color::Gray);
    }

    fn playstation1(&mut self) {
        self.body(PS3_BODY, Color::Gray);
        self.shoulders(false, 24.6);
        self.d_pad(-13.6, 8.6, 3.2, 1.0);
        self.ps_face(13.7, 8.7, 3.5, 1.4);

        let select = self.gamepad.buttons.select;
        let start = self.gamepad.buttons.start;
        self.small_button(-4.0, 8.1, "SELECT", select, true);
        self.small_button(4.0, 8.1, "START", start, true);
    }

    fn playstation2(&mut self) {
        self.body(PS3_BODY, Color::Gray);
        self.shoulders(false, 24.6);
        self.d_pad(-13.6, 8.6, 3.2, 1.0);
        self.ps_face(13.7, 8.7, 3.5, 1.4);

        let select = self.gamepad.buttons.select;
        let start = self.gamepad.buttons.start;
        self.small_button(-4.0, 8.1, "SELECT", select, true);
        self.small_button(4.0, 8.1, "START", start, true);

        let analog = self.gamepad.buttons.mode;
        self.pill(0.0, 6.4, 3.2, 1.4, analog);
        self.text_center(0.0, 4.4, "ANALOG", label_color(analog), false);
        self.circle(0.0, 2.9, 0.5, active(analog));

        self.stick(-7.15, 3.5, true);
        self.stick(7.15, 3.5, false);
    }

    fn playstation3(&mut self) {
        self.body(PS3_BODY, Color::Gray);
        self.shoulders(false, 24.6);
        self.d_pad(-13.6, 8.6, 3.2, 1.0);
        self.ps_face(13.7, 8.7, 3.5, 1.4);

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
        self.shoulders(false, 24.3);
        self.d_pad(-14.4, 7.0, 3.2, 1.0);
        self.ps_face(14.4, 7.0, 3.5, 1.4);

        self.touchpad(0.0, 9.3, 14.7, 8.4);
        self.line(-4.5, 13.2, 4.5, 13.2, Color::Blue);

        let share = self.gamepad.buttons.select;
        let options = self.gamepad.buttons.start;
        self.pill(-9.6, 11.6, 3.0, 1.6, share);
        self.pill(9.6, 11.6, 3.0, 1.6, options);
        self.text_center(-9.6, 14.2, "SHARE", label_color(share), false);
        self.text_center(9.6, 14.2, "OPTIONS", label_color(options), false);

        self.ps_button(0.0, 0.5);
        self.stick(-7.4, 0.7, true);
        self.stick(7.4, 0.7, false);
    }

    fn playstation5(&mut self) {
        self.body(PS5_BODY, Color::Gray);
        self.shoulders(false, 21.9);
        self.d_pad(-12.8, 10.0, 2.7, 0.85);
        self.ps_face(12.8, 9.8, 2.7, 1.12);

        self.touchpad(0.0, 11.2, 16.0, 7.2);
        self.line(-8.0, 8.0, -8.0, 14.6, Color::Blue);
        self.line(8.0, 8.0, 8.0, 14.6, Color::Blue);

        let create = self.gamepad.buttons.select;
        let options = self.gamepad.buttons.start;
        self.pill(-10.0, 13.4, 2.8, 1.5, create);
        self.pill(10.0, 13.4, 2.8, 1.5, options);
        self.text_center(-10.0, 15.5, "CREATE", label_color(create), false);
        self.text_center(10.0, 15.5, "OPTIONS", label_color(options), false);

        self.pill(0.0, 1.5, 2.4, 1.1, false);
        self.ps_button(0.0, 4.6);
        self.stick_sized(-6.7, 5.0, true, 3.0);
        self.stick_sized(6.7, 5.0, false, 3.0);
    }

    fn xbox360(&mut self) {
        self.body(XBOX360_BODY, Color::Gray);
        self.shoulders(true, 24.2);
        self.stick(-14.0, 0.1, true);
        self.d_pad(-7.0, -6.6, 2.8, 0.85);
        self.xbox_face(14.0, 1.5, 3.3, 1.6);
        self.stick(6.4, -6.4, false);
        self.guide_button(0.0, 2.3, Some(Color::Green), "X");

        let back = self.gamepad.buttons.select;
        let start = self.gamepad.buttons.start;
        self.small_button(-4.9, 1.1, "BACK", back, true);
        self.small_button(5.1, 1.1, "START", start, true);
    }

    fn xbox(&mut self) {
        self.body(XBOX_BODY, Color::Gray);
        self.shoulders(true, 24.2);
        self.stick(-14.0, 0.3, true);
        self.d_pad(-7.0, -6.4, 2.8, 0.85);
        self.xbox_face(14.0, 1.6, 3.3, 1.6);
        self.stick(6.4, -6.2, false);
        self.guide_button(0.0, 2.6, None, "X");

        let view = self.gamepad.buttons.select;
        let menu = self.gamepad.buttons.start;
        self.small_button(-4.8, 1.1, "VIEW", view, true);
        self.small_button(4.8, 1.1, "MENU", menu, true);
        self.pill(0.0, -1.8, 2.6, 1.3, false);
        self.text_center(0.0, -4.4, "SHARE", Color::Gray, false);
    }

    fn standard(&mut self) {
        self.body(PS4_BODY, Color::Gray);
        self.shoulders(false, 24.3);
        self.d_pad(-14.4, 7.0, 3.2, 1.0);
        self.xbox_face(14.4, 7.0, 3.6, 1.8);

        let select = self.gamepad.buttons.select;
        let start = self.gamepad.buttons.start;
        self.small_button(-4.0, 8.1, "SELECT", select, true);
        self.small_button(4.0, 8.1, "START", start, true);

        self.guide_button(0.0, 5.0, None, "M");
        self.stick(-7.4, 1.0, true);
        self.stick(7.4, 1.0, false);
    }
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
    (-19.20, 9.13),
    (-19.43, 8.63),
    (-19.69, 7.97),
    (-19.99, 7.15),
    (-20.32, 6.17),
    (-20.67, 5.03),
    (-21.02, 3.88),
    (-21.34, 2.73),
    (-21.66, 1.56),
    (-21.96, 0.40),
    (-22.21, -0.69),
    (-22.43, -1.70),
    (-22.61, -2.62),
    (-22.75, -3.47),
    (-22.85, -4.27),
    (-22.93, -5.02),
    (-22.98, -5.72),
    (-23.00, -6.38),
    (-22.99, -7.02),
    (-22.96, -7.64),
    (-22.90, -8.25),
    (-22.82, -8.83),
    (-22.72, -9.40),
    (-22.58, -9.94),
    (-22.43, -10.46),
    (-22.25, -10.95),
    (-22.06, -11.39),
    (-21.85, -11.76),
    (-21.63, -12.06),
    (-21.39, -12.31),
    (-21.11, -12.52),
    (-20.79, -12.68),
    (-20.42, -12.81),
    (-20.00, -12.90),
    (-19.44, -12.96),
    (-18.72, -13.00),
    (-17.86, -13.00),
    (-16.85, -12.98),
    (-16.03, -12.94),
    (-15.39, -12.88),
    (-14.94, -12.82),
    (-14.67, -12.73),
    (-14.29, -12.57),
    (-13.78, -12.32),
    (-13.15, -11.99),
    (-12.41, -11.58),
    (-11.50, -11.19),
    (-10.44, -10.82),
    (-9.22, -10.47),
    (-7.85, -10.14),
    (-6.53, -9.88),
    (-5.26, -9.68),
    (-4.05, -9.56),
    (-2.89, -9.51),
    (-1.56, -9.48),
    (-0.05, -9.49),
    (1.62, -9.53),
    (3.47, -9.61),
    (5.20, -9.75),
    (6.81, -9.95),
    (8.29, -10.23),
    (9.66, -10.56),
    (10.85, -10.91),
    (11.86, -11.28),
    (12.69, -11.65),
    (13.34, -12.03),
    (13.92, -12.35),
    (14.43, -12.59),
    (14.87, -12.76),
    (15.24, -12.85),
    (15.80, -12.92),
    (16.56, -12.96),
    (17.50, -12.97),
    (18.64, -12.96),
    (19.55, -12.92),
    (20.24, -12.87),
    (20.70, -12.79),
    (20.93, -12.69),
    (21.15, -12.57),
    (21.36, -12.43),
    (21.54, -12.26),
    (21.71, -12.08),
    (21.89, -11.77),
    (22.09, -11.34),
    (22.30, -10.80),
    (22.52, -10.13),
    (22.70, -9.43),
    (22.84, -8.69),
    (22.94, -7.91),
    (22.99, -7.09),
    (23.00, -6.24),
    (22.97, -5.37),
    (22.89, -4.46),
    (22.77, -3.52),
    (22.61, -2.50),
    (22.39, -1.39),
    (22.12, -0.19),
    (21.81, 1.09),
    (21.48, 2.34),
    (21.14, 3.56),
    (20.79, 4.75),
    (20.44, 5.91),
    (20.11, 6.91),
    (19.82, 7.75),
    (19.56, 8.43),
    (19.33, 8.94),
    (19.01, 9.50),
    (18.62, 10.10),
    (18.15, 10.75),
    (17.59, 11.43),
    (17.05, 12.04),
    (16.53, 12.56),
    (16.03, 13.01),
    (15.55, 13.37),
    (15.04, 13.70),
    (14.52, 13.99),
    (13.97, 14.24),
    (13.39, 14.45),
    (12.82, 14.63),
    (12.26, 14.78),
    (11.69, 14.89),
    (11.13, 14.97),
    (10.60, 15.00),
    (10.09, 14.99),
    (9.61, 14.93),
    (9.16, 14.82),
    (8.75, 14.67),
    (8.37, 14.48),
    (8.04, 14.26),
    (7.76, 13.99),
    (7.39, 13.82),
    (6.96, 13.75),
    (6.45, 13.77),
    (5.86, 13.90),
    (4.75, 13.99),
    (3.11, 14.04),
    (0.93, 14.06),
    (-1.78, 14.03),
    (-3.89, 13.99),
    (-5.43, 13.93),
    (-6.37, 13.84),
    (-6.73, 13.74),
    (-7.09, 13.74),
    (-7.46, 13.84),
    (-7.83, 14.04),
    (-8.21, 14.35),
    (-8.65, 14.60),
    (-9.13, 14.78),
    (-9.67, 14.90),
    (-10.27, 14.95),
    (-10.86, 14.96),
    (-11.45, 14.92),
    (-12.03, 14.82),
    (-12.62, 14.68),
    (-13.17, 14.52),
    (-13.71, 14.33),
    (-14.22, 14.12),
    (-14.71, 13.89),
    (-15.17, 13.62),
    (-15.62, 13.33),
    (-16.04, 13.00),
    (-16.44, 12.65),
    (-16.86, 12.24),
    (-17.29, 11.78),
    (-17.72, 11.27),
    (-18.17, 10.72),
    (-18.57, 10.17),
    (-18.91, 9.64),
];

const XBOX360_BODY: &[(f64, f64)] = &[
    (-23.41, -3.44),
    (-23.51, -4.52),
    (-23.54, -5.54),
    (-23.51, -6.51),
    (-23.42, -7.42),
    (-23.27, -8.27),
    (-23.11, -8.99),
    (-22.95, -9.58),
    (-22.78, -10.03),
    (-22.60, -10.36),
    (-22.42, -10.67),
    (-22.21, -10.95),
    (-21.99, -11.23),
    (-21.76, -11.48),
    (-21.52, -11.71),
    (-21.26, -11.92),
    (-20.99, -12.11),
    (-20.71, -12.28),
    (-20.42, -12.42),
    (-20.11, -12.55),
    (-19.79, -12.66),
    (-19.46, -12.74),
    (-19.02, -12.79),
    (-18.48, -12.80),
    (-17.84, -12.77),
    (-17.10, -12.70),
    (-16.15, -12.51),
    (-14.99, -12.20),
    (-13.62, -11.77),
    (-12.03, -11.22),
    (-10.40, -10.74),
    (-8.73, -10.33),
    (-7.02, -10.00),
    (-5.26, -9.73),
    (-3.78, -9.52),
    (-2.58, -9.37),
    (-1.65, -9.28),
    (-1.01, -9.24),
    (-0.36, -9.22),
    (0.29, -9.22),
    (0.93, -9.24),
    (1.58, -9.28),
    (2.51, -9.37),
    (3.71, -9.52),
    (5.19, -9.73),
    (6.94, -9.99),
    (8.66, -10.33),
    (10.33, -10.74),
    (11.96, -11.22),
    (13.54, -11.77),
    (14.92, -12.20),
    (16.09, -12.51),
    (17.06, -12.70),
    (17.81, -12.76),
    (18.49, -12.78),
    (19.09, -12.74),
    (19.60, -12.66),
    (20.04, -12.52),
    (20.45, -12.34),
    (20.84, -12.13),
    (21.20, -11.88),
    (21.53, -11.60),
    (21.85, -11.28),
    (22.13, -10.93),
    (22.40, -10.54),
    (22.64, -10.13),
    (22.85, -9.68),
    (23.03, -9.20),
    (23.19, -8.69),
    (23.32, -8.16),
    (23.42, -7.58),
    (23.49, -6.95),
    (23.53, -6.29),
    (23.54, -5.57),
    (23.53, -4.85),
    (23.48, -4.11),
    (23.40, -3.35),
    (23.29, -2.59),
    (23.15, -1.78),
    (22.96, -0.94),
    (22.74, -0.07),
    (22.48, 0.85),
    (22.19, 1.77),
    (21.87, 2.72),
    (21.53, 3.68),
    (21.15, 4.65),
    (20.79, 5.52),
    (20.46, 6.27),
    (20.15, 6.93),
    (19.87, 7.48),
    (19.36, 8.27),
    (18.63, 9.29),
    (17.68, 10.54),
    (16.51, 12.03),
    (15.54, 13.20),
    (14.79, 14.04),
    (14.25, 14.55),
    (13.91, 14.75),
    (13.58, 14.87),
    (13.24, 14.91),
    (12.91, 14.89),
    (12.58, 14.79),
    (12.14, 14.56),
    (11.59, 14.19),
    (10.93, 13.68),
    (10.17, 13.04),
    (9.50, 12.53),
    (8.92, 12.14),
    (8.43, 11.88),
    (8.04, 11.75),
    (7.52, 11.74),
    (6.87, 11.86),
    (6.11, 12.09),
    (5.22, 12.45),
    (4.31, 12.73),
    (3.39, 12.95),
    (2.45, 13.09),
    (1.49, 13.16),
    (0.53, 13.20),
    (-0.43, 13.20),
    (-1.39, 13.17),
    (-2.35, 13.11),
    (-3.26, 12.98),
    (-4.12, 12.78),
    (-4.93, 12.51),
    (-5.68, 12.18),
    (-6.31, 11.92),
    (-6.81, 11.74),
    (-7.18, 11.64),
    (-7.43, 11.62),
    (-7.72, 11.65),
    (-8.06, 11.74),
    (-8.46, 11.88),
    (-8.90, 12.08),
    (-9.40, 12.38),
    (-9.98, 12.79),
    (-10.62, 13.29),
    (-11.33, 13.90),
    (-11.92, 14.37),
    (-12.37, 14.70),
    (-12.70, 14.90),
    (-12.91, 14.96),
    (-13.11, 14.99),
    (-13.31, 15.00),
    (-13.50, 14.99),
    (-13.69, 14.95),
    (-13.91, 14.85),
    (-14.16, 14.70),
    (-14.43, 14.49),
    (-14.74, 14.22),
    (-15.18, 13.76),
    (-15.75, 13.12),
    (-16.45, 12.28),
    (-17.28, 11.25),
    (-17.99, 10.35),
    (-18.57, 9.59),
    (-19.02, 8.96),
    (-19.35, 8.46),
    (-19.72, 7.81),
    (-20.12, 7.00),
    (-20.58, 6.02),
    (-21.07, 4.89),
    (-21.53, 3.73),
    (-21.96, 2.54),
    (-22.36, 1.31),
    (-22.72, 0.06),
    (-23.02, -1.16),
    (-23.25, -2.32),
];

#[cfg(test)]
mod tests {
    use super::ControllerModel;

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
}
