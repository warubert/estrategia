use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::Button,
};

#[derive(Component)]
pub struct WindowPanel;

#[derive(Component)]
pub struct WindowButton(pub Entity);

#[derive(Component)]
pub struct WindowButtonFocus;

pub struct WindowParts {
    pub panel: Entity,
    pub content: Entity,
}

pub fn spawn_window(
    commands: &mut Commands,
    font: &Handle<Font>,
    title: &str,
    mut layout: Node,
    visibility: Visibility,
) -> WindowParts {
    layout.padding = UiRect::all(px(14));
    layout.flex_direction = FlexDirection::Column;
    layout.align_items = AlignItems::Stretch;
    layout.row_gap = px(10);

    let panel = commands
        .spawn((
            WindowPanel,
            Hovered::default(),
            layout,
            BackgroundColor(Color::srgba(0.08, 0.08, 0.08, 0.92)),
            BorderColor::all(Color::srgb(0.55, 0.55, 0.55)),
            visibility,
        ))
        .id();
    let title = commands
        .spawn((
            Text::new(title),
            TextFont::from_font_size(FontSize::Px(22.0)).with_font(font.clone()),
            TextColor(Color::WHITE),
        ))
        .id();
    let content = commands
        .spawn((
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                ..default()
            },
            WindowContent,
        ))
        .id();
    commands.entity(panel).add_children(&[title, content]);

    WindowParts { panel, content }
}

#[derive(Component)]
pub struct WindowContent;

pub fn spawn_button(
    commands: &mut Commands,
    parent: Entity,
    font: &Handle<Font>,
    label: &str,
    enabled: bool,
) -> Entity {
    let label = commands
        .spawn((
            Text::new(label),
            TextFont::from_font_size(FontSize::Px(20.0)).with_font(font.clone()),
            TextColor(Color::WHITE),
        ))
        .id();
    let button = commands
        .spawn((
            Button,
            Hovered::default(),
            WindowButton(label),
            Node {
                width: percent(100),
                min_height: px(40),
                padding: UiRect::all(px(8)),
                border: UiRect::all(px(1)),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.16, 0.16, 0.16)),
            BorderColor::all(Color::srgb(0.38, 0.38, 0.38)),
        ))
        .id();
    commands.entity(button).add_child(label);
    commands.entity(parent).add_child(button);
    if !enabled {
        commands.entity(button).insert(InteractionDisabled);
    }
    button
}

#[allow(clippy::type_complexity)]
type ButtonAppearanceQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Hovered,
        Has<Pressed>,
        Has<InteractionDisabled>,
        Has<WindowButtonFocus>,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    With<WindowButton>,
>;

pub fn update_button_appearance(mut buttons: ButtonAppearanceQuery<'_, '_>) {
    for (hovered, pressed, disabled, focused, mut background, mut border) in &mut buttons {
        let (fill, outline) = button_colors(disabled, pressed, focused, hovered.get());
        background.0 = fill;
        border.set_all(outline);
    }
}

fn button_colors(disabled: bool, pressed: bool, focused: bool, hovered: bool) -> (Color, Color) {
    if disabled {
        (Color::srgb(0.2, 0.2, 0.2), Color::srgb(0.35, 0.35, 0.35))
    } else if pressed {
        (Color::srgb(0.3, 0.3, 0.3), Color::srgb(0.85, 0.85, 0.85))
    } else if focused {
        (Color::srgb(0.26, 0.25, 0.12), Color::srgb(1.0, 0.84, 0.0))
    } else if hovered {
        (Color::srgb(0.24, 0.24, 0.24), Color::srgb(0.75, 0.75, 0.75))
    } else {
        (Color::srgb(0.16, 0.16, 0.16), Color::srgb(0.38, 0.38, 0.38))
    }
}

pub fn update_button_text_color(
    buttons: Query<(&WindowButton, Has<InteractionDisabled>)>,
    mut label_colors: Query<&mut TextColor>,
) {
    for (button, disabled) in &buttons {
        label_colors
            .get_mut(button.0)
            .expect("window button label must remain available")
            .0 = button_text_color(disabled);
    }
}

fn button_text_color(disabled: bool) -> Color {
    if disabled {
        Color::srgb(0.6, 0.6, 0.6)
    } else {
        Color::WHITE
    }
}

#[cfg(test)]
#[path = "../../tests/unit/window.rs"]
mod tests;
