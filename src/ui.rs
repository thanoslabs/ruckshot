use bevy::prelude::*;
#[derive(bevy::ecs::system::SystemParam)]
pub struct OverlayState<'w> {
    pub inventory: Res<'w, crate::inventory_ui::InventoryView>,
    pub build: Res<'w, crate::augments::RunBuild>,
    pub extraction: Res<'w, crate::extraction::Extraction>,
}
impl OverlayState<'_> {
    pub fn picking(&self) -> bool {
        !self.inventory.open && !self.build.choices.is_empty() && self.extraction.active.is_none()
    }
}

pub const INK: Color = Color::srgb_u8(20, 17, 29);
pub const PANEL: Color = Color::srgb_u8(34, 31, 45);
pub const SLOT: Color = Color::srgb_u8(55, 51, 69);
pub const CREAM: Color = Color::srgb_u8(255, 241, 216);
pub const MUTED: Color = Color::srgb_u8(195, 184, 205);
pub const GOLD: Color = Color::srgb_u8(255, 202, 72);
pub const MINT: Color = Color::srgb_u8(115, 224, 206);
pub const RED: Color = Color::srgb_u8(255, 112, 105);

pub fn install(fonts: Option<ResMut<Assets<Font>>>) {
    if let Some(mut fonts) = fonts {
        fonts.insert(
            Handle::<Font>::default().id(),
            Font::try_from_bytes(include_bytes!("../assets/ruckshot.ttf").to_vec())
                .expect("embedded pixel font"),
        );
    }
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x),
        top: Val::Px(y),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    }
}
pub fn label(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value.into()),
        TextFont::from_font_size(size),
        TextColor(color),
    )
}
pub fn write(
    p: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    value: impl Into<String>,
    size: f32,
    color: Color,
) {
    p.spawn((
        Node {
            width: Val::Auto,
            height: Val::Auto,
            ..rect(x, y, 0., 0.)
        },
        label(value, size, color),
        TextLayout::new_with_no_wrap(),
    ));
}
pub fn modal(z: i32) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        GlobalZIndex(z),
        BackgroundColor(Color::srgba(0.05, 0.04, 0.10, 0.78)),
    )
}
pub fn panel(w: f32, h: f32) -> impl Bundle {
    (
        Node {
            width: Val::Px(w),
            height: Val::Px(h),
            border: UiRect::all(Val::Px(4.)),
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor(INK),
    )
}
pub fn button(action: impl Component, node: Node, primary: bool) -> impl Bundle {
    (
        action,
        Button,
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(2.)),
            ..node
        },
        BorderColor(INK),
        BackgroundColor(if primary { GOLD } else { SLOT }),
    )
}
type Buttons<'w, 's> = Query<
    'w,
    's,
    (&'static Interaction, &'static mut BorderColor),
    (With<Button>, Changed<Interaction>),
>;
pub fn highlight(mut buttons: Buttons) {
    for (state, mut border) in &mut buttons {
        border.0 = match state {
            Interaction::None => INK,
            Interaction::Hovered => CREAM,
            Interaction::Pressed => MINT,
        };
    }
}

// Leave room for the largest dialog and its border at every window size.
pub fn fit(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    settings: Res<crate::settings::GameSettings>,
    mut scale: ResMut<bevy::ui::UiScale>,
) {
    if let Some(window) = windows.iter().next() {
        let fit = settings
            .ui_scale
            .min(window.width() / 880.)
            .min(window.height() / 490.)
            .max(0.01);
        if scale.0 != fit {
            scale.0 = fit;
        }
    }
}

pub fn not_picking(overlays: OverlayState) -> bool {
    !overlays.picking()
}
