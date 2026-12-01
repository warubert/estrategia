use super::*;

#[test]
fn disabled_button_text_uses_light_gray() {
    assert_eq!(button_text_color(true), Color::srgb(0.6, 0.6, 0.6));
}

#[test]
fn enabled_button_text_remains_white() {
    assert_eq!(button_text_color(false), Color::WHITE);
}

#[test]
fn pressed_button_uses_neutral_gray_colors() {
    assert_eq!(
        button_colors(false, true, false, false),
        (Color::srgb(0.3, 0.3, 0.3), Color::srgb(0.85, 0.85, 0.85))
    );
}

#[test]
fn disabled_button_uses_gray_instead_of_near_black() {
    assert_eq!(
        button_colors(true, false, false, false),
        (Color::srgb(0.2, 0.2, 0.2), Color::srgb(0.35, 0.35, 0.35))
    );
}
