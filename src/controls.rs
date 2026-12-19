use macroquad::prelude::*;
use std::cell::RefCell;
thread_local! {
    static FONT: RefCell<Option<Font>> = const { RefCell::new(None) };
    static ACTIVE_SLIDER: RefCell<Option<String>> = const { RefCell::new(None) };
}
pub fn set_font(font: Font) {
    FONT.with(|f| *f.borrow_mut() = Some(font));
}
fn text_width(text: &str, size: u16) -> f32 {
    FONT.with(|f| measure_text(text, f.borrow().as_ref(), size, 1.0).width)
}
pub const TEXT: Color = Color::new(0.87, 0.90, 0.92, 1.0);
pub const MUTED: Color = Color::new(0.47, 0.53, 0.57, 1.0);
pub const ACCENT: Color = Color::new(0.36, 0.87, 0.72, 1.0);
pub fn label(text: &str, x: f32, y: f32, size: f32, color: Color) {
    FONT.with(|f| {
        draw_text_ex(
            text,
            x,
            y,
            TextParams {
                font: f.borrow().as_ref(),
                font_size: size as u16,
                color,
                ..Default::default()
            },
        );
    });
}
pub fn button(rect: Rect, title: &str, selected: bool) -> bool {
    let hover = rect.contains(mouse_position().into());
    let color = if selected {
        Color::from_rgba(26, 64, 56, 255)
    } else if hover {
        Color::from_rgba(41, 46, 51, 255)
    } else {
        Color::from_rgba(26, 31, 33, 255)
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
    let width = text_width(title, 18);
    label(
        title,
        rect.x + (rect.w - width) / 2.0,
        rect.y + rect.h / 2.0 + 6.0,
        18.0,
        if selected { ACCENT } else { TEXT },
    );
    hover && is_mouse_button_pressed(MouseButton::Left)
}
pub fn toggle(x: f32, y: f32, title: &str, value: &mut bool) {
    if Rect::new(x, y - 16.0, 242.0, 28.0).contains(mouse_position().into())
        && is_mouse_button_pressed(MouseButton::Left)
    {
        *value = !*value;
    }
    draw_rectangle_lines(
        x,
        y - 12.0,
        15.0,
        15.0,
        1.0,
        if *value { ACCENT } else { MUTED },
    );
    if *value {
        draw_line(x + 3.0, y - 5.0, x + 6.0, y - 2.0, 2.0, ACCENT);
        draw_line(x + 6.0, y - 2.0, x + 12.0, y - 9.0, 2.0, ACCENT);
    }
    label(title, x + 27.0, y, 19.0, TEXT);
}
pub fn slider(x: f32, y: f32, title: &str, value: &mut f32, range: (f32, f32), display: &str) {
    label(title, x, y, 18.0, MUTED);
    let width = text_width(display, 18);
    label(display, x + 242.0 - width, y, 18.0, TEXT);
    let track_y = y + 19.0;
    let active = ACTIVE_SLIDER.with(|active| {
        let mut active = active.borrow_mut();
        if !is_mouse_button_down(MouseButton::Left) {
            *active = None;
        }
        if is_mouse_button_pressed(MouseButton::Left)
            && Rect::new(x - 5.0, track_y - 11.0, 252.0, 24.0).contains(mouse_position().into())
        {
            *active = Some(title.to_owned());
        }
        active.as_deref() == Some(title)
    });
    if active {
        *value = range.0 + ((mouse_position().0 - x) / 242.0).clamp(0.0, 1.0) * (range.1 - range.0);
    }
    let fraction = (*value - range.0) / (range.1 - range.0);
    draw_line(
        x,
        track_y,
        x + 242.0,
        track_y,
        2.0,
        Color::from_rgba(48, 56, 59, 255),
    );
    draw_line(x, track_y, x + 242.0 * fraction, track_y, 2.0, ACCENT);
    draw_circle(x + 242.0 * fraction, track_y, 4.0, ACCENT);
}
