use crate::{
    GameState, art::PixelArt, equipment::Loadout, hud::Icons, items::Stack, playtest::MenuAction,
    seed::SeedSelection, stash::Stash, ui::*,
};
use bevy::prelude::*;
#[derive(Component)]
struct StashUi;
#[derive(Component, Clone, Copy)]
enum StashAction {
    Deposit(usize),
    Withdraw(usize),
    Page(usize, usize),
}
#[derive(Resource, Default)]
struct Pages([usize; 2]);
const PER_PAGE: usize = 10;
pub struct StashUiPlugin;
impl Plugin for StashUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pages>()
            .add_systems(Update, (interact, draw).chain());
    }
}
fn interact(
    state: Res<State<GameState>>,
    buttons: Query<(&Interaction, &StashAction), Changed<Interaction>>,
    mut stash: ResMut<Stash>,
    mut loadout: ResMut<Loadout>,
    mut pages: ResMut<Pages>,
) {
    if *state.get() != GameState::Menu {
        return;
    }
    for (interaction, action) in &buttons {
        if *interaction == Interaction::Pressed {
            match *action {
                StashAction::Deposit(index) => {
                    crate::stash::deposit_at(&mut stash, &mut loadout, index);
                }
                StashAction::Withdraw(index) => {
                    crate::stash::withdraw_at(&mut stash, &mut loadout, index);
                }
                StashAction::Page(list, page) => pages.0[list] = page,
            }
        }
    }
}
fn stacks(p: &mut ChildSpawnerCommands, icons: &Icons, list: usize, page: usize, items: &[Stack]) {
    let y = 56. + list as f32 * 142.;
    let last = items.len().saturating_sub(1) / PER_PAGE;
    let page = page.min(last);
    write(
        p,
        316.,
        y,
        format!("{}  {}", ["CARRIED", "BANKED"][list], items.len()),
        16.,
        MUTED,
    );
    if last > 0 {
        write(p, 653., y, format!("{}/{}", page + 1, last + 1), 16., CREAM);
        for (x, to, text) in [
            (608., page.saturating_sub(1), "<"),
            (752., (page + 1).min(last), ">"),
        ] {
            p.spawn(button(
                StashAction::Page(list, to),
                rect(x, y - 5., 36., 26.),
                false,
            ))
            .with_child(label(text, 18., GOLD));
        }
    }
    if items.is_empty() {
        write(
            p,
            316.,
            y + 45.,
            ["Pack empty", "Extract with loot to fill your stash."][list],
            16.,
            CREAM,
        );
    }
    for (i, stack) in items
        .iter()
        .enumerate()
        .skip(page * PER_PAGE)
        .take(PER_PAGE)
    {
        let action = if list == 0 {
            StashAction::Deposit(i)
        } else {
            StashAction::Withdraw(i)
        };
        p.spawn(button(
            action,
            rect(
                316. + (i % 5) as f32 * 98.,
                y + 25. + (i % PER_PAGE / 5) as f32 * 53.,
                94.,
                50.,
            ),
            false,
        ))
        .with_children(|b| {
            b.spawn((
                rect(2., 0., 28., 28.),
                ImageNode::new(icons.item(stack.item)),
            ));
            write(b, 40., 4., format!("x{}", stack.count), 15., CREAM);
            write(b, 5., 28., stack.item.definition().name, 13., MUTED);
        });
    }
}
type MenuData<'w> = (
    Res<'w, Stash>,
    Res<'w, Loadout>,
    Res<'w, Pages>,
    Res<'w, SeedSelection>,
);
fn draw(
    mut commands: Commands,
    state: Res<State<GameState>>,
    (stash, loadout, pages, seed): MenuData,
    icons: Option<Res<Icons>>,
    art: Option<Res<PixelArt>>,
    old: Query<Entity, With<StashUi>>,
) {
    if !state.is_changed()
        && !stash.is_changed()
        && !loadout.is_changed()
        && !pages.is_changed()
        && !seed.is_changed()
    {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    if *state.get() != GameState::Menu {
        return;
    }
    let (Some(icons), Some(art)) = (icons, art) else {
        return;
    };
    commands.spawn((StashUi, modal(11))).with_children(|root| {
        root.spawn(panel(844., 458.)).with_children(|p| {
            write(p, 26., 18., "RUCK", 50., CREAM);
            write(p, 146., 18., "SHOT", 50., GOLD);
            p.spawn((
                rect(28., 91., 96., 96.),
                ImageNode::new(art.player[0].clone()),
            ));
            write(p, 140., 98., "Civvie", 22., CREAM);
            write(p, 140., 130., loadout.pack.definition().name, 16., MUTED);
            let (w, h) = loadout.storage.dimensions();
            let used: usize = loadout
                .storage
                .entries()
                .iter()
                .map(|s| s.stack.item.cells(s.rotated).len())
                .sum();
            write(
                p,
                140.,
                158.,
                format!("{:.1} kg  {used}/{}", loadout.grams() as f32 / 1000., w * h),
                15.,
                GOLD,
            );
            write(p, 30., 216., "EQUIPPED", 16., MUTED);
            for (i, item) in [loadout.pack, loadout.armor, loadout.shield]
                .into_iter()
                .chain(loadout.weapons)
                .enumerate()
            {
                let x = 30. + (i % 3) as f32 * 73.;
                let y = 244. + (i / 3) as f32 * 60.;
                p.spawn((rect(x, y, 68., 54.), BackgroundColor(SLOT)));
                p.spawn((
                    rect(x + 10., y + 3., 48., 48.),
                    ImageNode::new(icons.item(item)),
                ));
            }
            write(p, 316., 14., "Field stash", 28., CREAM);
            write(p, 549., 23., "Click a stack to transfer", 16., MINT);
            let carried: Vec<_> = loadout.storage.entries().iter().map(|e| e.stack).collect();
            stacks(p, &icons, 0, pages.0[0], &carried);
            stacks(p, &icons, 1, pages.0[1], &stash.items);
            for (x, key, text) in [
                (316., KeyCode::KeyK, "[K] Deposit first"),
                (562., KeyCode::KeyL, "[L] Withdraw last"),
            ] {
                p.spawn(button(MenuAction(key), rect(x, 338., 237., 36.), false))
                    .with_child(label(text, 16., CREAM));
            }
            p.spawn((rect(26., 384., 774., 2.), BackgroundColor(SLOT)));
            let digits = if seed.digits.is_empty() {
                "Random"
            } else {
                &seed.digits
            };
            write(p, 30., 402., format!("Seed  {digits}"), 18., GOLD);
            write(p, 338., 403., "Type digits / Del clears", 15., MUTED);
            p.spawn(button(
                MenuAction(KeyCode::Enter),
                rect(606., 394., 194., 44.),
                true,
            ))
            .with_child(label("[ENTER] Deploy", 19., INK));
        });
    });
}
