//! Better Ping Display for Horizon: each player's ping as a number beside the
//! player list, with the original mod's colour and format settings.
//!
//! A client mod. The original is vladmarica's Better Ping Display (MIT); this
//! port is by Xileon-exe. `PARITY.md` lists what this Horizon build lets it keep.

mod logic;

use std::sync::{Mutex, PoisonError};

use mod_api::client::hud_layout::PoseOp;
use mod_api::{
    ClientHost, ClientTickPostEvent, Config, ConfigFile, ConfigKind, ConfigLoadingEvent,
    ConfigReloadingEvent, DrawContext, GuiDraw, GuiLayerPostEvent, Hooks, HostSide, HudMode,
    KeyConflictContext, KeyRegistration, RegisterConfigsEvent, Registrar, RegistrationContext,
    SettingSpec, Text,
};

pub use logic::Settings;

/// The original's mod id, kept so the config keys and file name match it.
pub const MOD_ID: &str = "betterpingdisplay";
/// The player list's HUD layer, the one this mod draws with.
pub const TAB_LIST_LAYER: &str = "minecraft:tab_list";
/// The vanilla key mapping that shows the player list (`Options.keyPlayerList`).
pub const PLAYER_LIST_KEY: &str = "key.playerlist";
/// The physical key the player list is bound to by default, used only when the
/// mapping above has no answer.
pub const PLAYER_LIST_FALLBACK_KEY: &str = "key.keyboard.tab";

/// The mod's own master switch, the toggle the Mods page shows: one setting, so
/// the screen's toggle and the Controls binding below can never disagree.
pub const ENABLED_SETTING: &str = "enabled";
/// The Controls binding that flips the master switch while playing. It has no
/// default key, and a binding with no key does nothing: the player picks one in
/// Options > Controls, like any other binding. It has no row on the Mods page.
pub const TOGGLE_KEY: &str = "toggle";
/// The key that means "unbound" (`InputConstants.UNKNOWN`).
pub const UNBOUND_KEY: &str = "key.keyboard.unknown";
/// The setting that scales the ping text.
pub const TEXT_SIZE_SETTING: &str = "ping_text_size";
/// `ping_text_size`'s options, the same order as `logic::TEXT_SCALES`.
pub const TEXT_SIZE_OPTIONS: &[&str] = &[
    "betterpingdisplay.configuration.ping_text_size.smaller",
    "betterpingdisplay.configuration.ping_text_size.small",
    "betterpingdisplay.configuration.ping_text_size.normal",
    "betterpingdisplay.configuration.ping_text_size.large",
    "betterpingdisplay.configuration.ping_text_size.larger",
];
/// The option `ping_text_size` starts on: 100%, the size the mod drew before.
pub const DEFAULT_TEXT_SIZE: usize = 2;

/// The mod's one state: the four options the config file holds.
#[derive(Default)]
struct BetterPingDisplay {
    settings: Mutex<Settings>,
}

impl BetterPingDisplay {
    fn settings(&self) -> Settings {
        self.settings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn load_config(&self, config: &ConfigFile) {
        if config.mod_id != MOD_ID {
            return;
        }
        *self.settings.lock().unwrap_or_else(PoisonError::into_inner) =
            logic::parse_settings(&config.text);
    }
}

#[mod_api::horizon_mod]
impl Hooks for BetterPingDisplay {
    /// The master switch on the Mods page, and the Controls binding that flips
    /// it at runtime.
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let _ = r.register_setting(
            SettingSpec::toggle(
                ENABLED_SETTING,
                "betterpingdisplay.configuration.enabled",
                true,
            )
            .tooltip("betterpingdisplay.configuration.enabled.tooltip"),
        );
        // The ping text's size: the game's font has one size, so the number is
        // drawn under a GUI scale of its own, snapped to whole device pixels.
        let _ = r.register_setting(
            SettingSpec::choice(
                TEXT_SIZE_SETTING,
                "betterpingdisplay.configuration.ping_text_size",
                TEXT_SIZE_OPTIONS.iter().copied(),
                DEFAULT_TEXT_SIZE,
            )
            .tooltip("betterpingdisplay.configuration.ping_text_size.tooltip"),
        );
        r.register_key_mapping(
            KeyRegistration::new(TOGGLE_KEY, UNBOUND_KEY)
                .label("betterpingdisplay.key.toggle")
                .context(KeyConflictContext::InGame),
        );
    }

    /// Each client tick: the Controls binding, when the player bound one, flips
    /// the master switch. The key is consumed one press at a time, as any other
    /// binding.
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        if !host.consume_click(MOD_ID, TOGGLE_KEY) {
            return;
        }
        let enabled = host.setting_bool(ENABLED_SETTING).unwrap_or(true);
        host.set_setting(MOD_ID, ENABLED_SETTING, if enabled { "false" } else { "true" });
    }

    /// `config/betterpingdisplay-client.toml`, the original's file, written
    /// with its default text when it is missing.
    fn register_configs(&self, _: HostSide<'_>, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(
            MOD_ID,
            ConfigKind::Client,
            &logic::default_config_text(),
        ));
    }

    /// `ModConfigEvent.Loading`: the file as the game read it.
    fn config_loading(&self, _: HostSide<'_>, event: &mut ConfigLoadingEvent<'_>) {
        self.load_config(event.config);
    }

    /// `ModConfigEvent.Reloading`: an edited file, without a restart.
    fn config_reloading(&self, _: HostSide<'_>, event: &mut ConfigReloadingEvent<'_>) {
        self.load_config(event.config);
    }

    /// After the player list draws: one ping per listed row, in the original's
    /// colours and format. This build gives a mod no ping slot of its own, so
    /// each number goes in the 13 px latency column at the right end of its own
    /// player row, right-aligned, and never leaves that row.
    ///
    /// The hook runs at every frame, so the mod first asks whether the game is
    /// showing the list: the player-list key mapping, the F1 state, and the
    /// game's rule that a local world with one listed player shows no list.
    fn gui_layer_post(&self, host: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
        if event.layer != TAB_LIST_LAYER {
            return;
        }
        // The master switch: off, the mod draws nothing at all, and the player
        // list keeps the game's own ping bars.
        if !host.setting_bool(ENABLED_SETTING).unwrap_or(true) {
            return;
        }
        let Some(tab) = host.client_session().client_tab_list() else {
            return;
        };
        if tab.entries.is_empty() {
            return;
        }

        let key_held = match host.mapping(PLAYER_LIST_KEY) {
            Ok(Some(mapping)) => mapping.down,
            _ => host.is_key_down(PLAYER_LIST_FALLBACK_KEY),
        };
        let local_world = host
            .client_session()
            .client_server()
            .is_some_and(|server| server.integrated_local);
        if !logic::list_visible(
            host.hud_mode() == HudMode::AllVisible,
            key_held,
            local_world,
            tab.entries.len(),
        ) {
            return;
        }

        let settings = self.settings();
        let screen_width = event.draw.size()[0] as i32;

        let scale = logic::text_scale(host.setting_choice(TEXT_SIZE_SETTING).unwrap_or(DEFAULT_TEXT_SIZE as u32));

        let mut name_widths = Vec::with_capacity(tab.entries.len());
        let mut labels = Vec::with_capacity(tab.entries.len());
        for entry in &tab.entries {
            let label = logic::format_ping(&settings.text_format, entry.latency);
            name_widths.push(host.text_width(&entry.display).unwrap_or(0));
            labels.push(label);
        }

        let header_lines = tab.header.as_ref().map_or(0, |header| {
            host.text_split(header, (screen_width - logic::PANEL_MARGIN).max(1))
                .map_or(0, |lines| lines.len() as i32)
        });

        let Some(rows) = logic::ping_rows(&name_widths, screen_width, header_lines) else {
            return;
        };

        for (index, label) in labels.iter().enumerate() {
            let Some(row) = rows.get(index) else {
                continue;
            };
            let color = settings.text_color_for(tab.entries[index].latency);
            let gui_scale = host.gui_scale().unwrap_or(1).max(1);
            draw_ping(&mut *event.draw, label, row, scale, color, gui_scale);
        }
    }
}

/// One ping number, right-aligned in its row, at `scale` times the font's own
/// size.
///
/// This build's `DrawContext::text` has one size, so a size other than 100% is
/// drawn through `gui_paint` under a GUI pose that scales the glyphs. Every
/// size is placed on whole device pixels (`gui_scale`), so the glyphs are never
/// drawn at a fractional offset: that is what softens scaled text.
fn draw_ping(
    draw: &mut dyn DrawContext,
    label: &str,
    row: &logic::PingRow,
    scale: f32,
    color: u32,
    gui_scale: u32,
) {
    let width = (draw.text_width(label) * scale).ceil() as i32;
    let x = logic::snap_to_device(logic::ping_text_x(row, width) as f32, gui_scale);
    let top = logic::snap_to_device(logic::text_top(row.top, scale), gui_scale);
    if (scale - 1.0).abs() < f32::EPSILON {
        draw.text(label, [x, top], color, true);
        return;
    }
    // The pose moves the glyphs to the row, then scales them about their own
    // top-left corner, so the text keeps the place the layout gave it.
    let _ = draw.gui_paint(&[
        GuiDraw::Push(vec![
            PoseOp::Translate(x, top),
            PoseOp::Scale(scale, scale),
        ]),
        GuiDraw::Text {
            text: Text::literal(label),
            x: 0,
            y: 0,
            color,
            shadow: true,
        },
        GuiDraw::Pop,
    ]);
}
