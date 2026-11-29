use super::*;

#[test]
fn attack_preview_highlights_adjacent_floor_tiles_only() {
    let game = Game::new();
    let highlights = tile_highlights(&game, TargetPreview::Attack(0));

    for y in 0..MAP {
        for x in 0..MAP {
            let expected = if [(2, 1), (2, 3), (1, 2), (3, 2)].contains(&(x, y)) {
                Some(TileHighlight::Attack)
            } else {
                None
            };
            assert_eq!(highlights[y][x], expected, "tile ({x}, {y})");
        }
    }
}

#[test]
fn changing_preview_modes_clears_attack_highlights_and_preserves_movement_range() {
    let mut game = Game::new();
    let movement = tile_highlights(&game, TargetPreview::Movement);
    assert_eq!(movement[2][3], Some(TileHighlight::Movement(1)));
    assert!(
        tile_highlights(&game, TargetPreview::None)
            .iter()
            .flatten()
            .all(Option::is_none)
    );

    game.end_player_turn();
    assert!(
        tile_highlights(&game, TargetPreview::Attack(0))
            .iter()
            .flatten()
            .all(Option::is_none)
    );
}

#[test]
fn ranged_preview_highlights_the_configured_straight_reach() {
    let game = Game::new();
    let highlights = tile_highlights(&game, TargetPreview::Attack(1));
    for y in 0..MAP {
        for x in 0..MAP {
            let expected = game.attackable_player_tiles(1).contains(&(x, y));
            assert_eq!(highlights[y][x] == Some(TileHighlight::Attack), expected);
        }
    }
    assert_eq!(highlights[2][7], Some(TileHighlight::Attack));
    assert_eq!(highlights[2][8], None);
    assert_eq!(highlights[3][3], None);
}

#[test]
fn attack_highlight_is_drawn_and_becomes_stronger_on_hover() {
    let mut normal = Geometry::default();
    let mut hovered = Geometry::default();
    draw_floor(
        &mut normal,
        0.0,
        0.0,
        0.0,
        false,
        Some(TileHighlight::Attack),
    );
    draw_floor(
        &mut hovered,
        0.0,
        0.0,
        0.0,
        true,
        Some(TileHighlight::Attack),
    );

    assert_eq!(
        normal.colors[0],
        Color::srgba(1.0, 0.35, 0.0, 0.3).to_linear().to_f32_array()
    );
    assert_eq!(
        hovered.colors[0],
        Color::srgba(1.0, 0.35, 0.0, 0.55)
            .to_linear()
            .to_f32_array()
    );
}
