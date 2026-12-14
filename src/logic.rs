//! The port's pure logic: ping colours, ping text formatting and the config file.
//!
//! This is a line-for-line port of the original mod's `PingColors`, `ColorUtil`,
//! `Config` and `RenderPingHandler` maths, with no game API in it, so it can be
//! unit-tested on the host.

/// The original's `PingColors.ALPHA_MASK`.
pub const ALPHA_MASK: u32 = 0xFF00_0000;
/// The original's `PingColors.PING_START`.
pub const PING_START: i32 = 0;
/// The original's `PingColors.PING_MID`.
pub const PING_MID: i32 = 150;
/// The original's `PingColors.PING_END`.
pub const PING_END: i32 = 300;
/// The original's `PingColors.COLOR_GREY` (unknown latency).
pub const COLOR_GREY: u32 = 0x0053_5353;
/// The original's `PingColors.COLOR_START` (0 ms).
pub const COLOR_START: u32 = 0x0000_E676;
/// The original's `PingColors.COLOR_MID` (150 ms).
pub const COLOR_MID: u32 = 0x00D6_CD30;
/// The original's `PingColors.COLOR_END` (300 ms and above).
pub const COLOR_END: u32 = 0x00E5_3935;

/// The original's `Config.DEFAULT_PING_TEXT_COLOR`.
pub const DEFAULT_TEXT_COLOR: &str = "#A0A0A0";
/// The original's `Config.DEFAULT_PING_TEXT_FORMAT`.
pub const DEFAULT_TEXT_FORMAT: &str = "%dms";

/// The original's `PlayerTabOverlayMixin.PLAYER_SLOT_EXTRA_WIDTH`: the extra
/// room the player list gives each entry for the ping text.
pub const PLAYER_SLOT_EXTRA_WIDTH: i32 = 45;
/// The width Horizon allots to an entry's latency column before a mod asks,
/// its `LATENCY_WIDTH`; the original adds its extra width to the same 13.
pub const VANILLA_LATENCY_WIDTH: i32 = 13;
/// The original's `RenderPingHandler.PING_TEXT_RENDER_OFFSET`: the ping text
/// moves this far left when the vanilla bars are drawn too.
pub const PING_TEXT_RENDER_OFFSET: i32 = -13;

/// The ping text's sizes, in the order `ping_text_size` lists its options:
/// 50%, 75%, 100%, 125% and 150% of the font's own size.
pub const TEXT_SCALES: [f32; 5] = [0.5, 0.75, 1.0, 1.25, 1.5];

/// The ping text's scale for a `ping_text_size` choice: an index outside the
/// options, or a kept value the game reads as one, keeps 100%.
pub fn text_scale(choice: u32) -> f32 {
    TEXT_SCALES.get(choice as usize).copied().unwrap_or(1.0)
}

/// The top of `text`'s glyphs in a row whose band starts at `top`, so a
/// smaller text stays centred on its row and a larger one grows both ways.
pub fn text_top(top: i32, scale: f32) -> f32 {
    top as f32 + (ROW_HEIGHT as f32 - ROW_HEIGHT as f32 * scale) * 0.5
}

/// `value` moved to the nearest whole device pixel: the window draws the GUI
/// scaled by `gui_scale`, so a glyph edge at `value` GUI pixels lands on
/// `value * gui_scale`. Text drawn between two device pixels is filtered, which
/// is what made the enlarged ping look soft; this keeps every origin on the
/// grid the window samples.
pub fn snap_to_device(value: f32, gui_scale: u32) -> f32 {
    let scale = gui_scale.max(1) as f32;
    (value * scale).round() / scale
}

/// The pinned game's `MAX_ROWS_PER_COL`.
pub const MAX_ROWS_PER_COL: i32 = 20;
/// The pinned game's row height: `row * 9`.
pub const ROW_HEIGHT: i32 = 9;
/// The pinned game's face column, added to every entry while it draws heads.
pub const FACE_WIDTH: i32 = 9;
/// The pinned game's gap between two player columns.
pub const COLUMN_GAP: i32 = 5;
/// The pinned game's top offset of the list.
pub const PANEL_TOP: i32 = 10;
/// The pinned game's free margin at each side of the screen.
pub const PANEL_MARGIN: i32 = 50;
/// The margin this port keeps between the ping text and the right edge of its
/// row, so the text's shadow stays inside the row's band.
pub const PING_TEXT_MARGIN: i32 = 1;
/// The pinned game's ping icon (`icon/ping_5`): 10 x 8 pixels, drawn at the
/// right end of the row's 13 px latency column.
pub const VANILLA_PING_ICON_WIDTH: i32 = 10;
/// How far the icon's left edge sits inside the row: `slot_width - 11`, as
/// `tab_list` draws it.
pub const VANILLA_PING_ICON_INSET: i32 = 11;

/// `ColorUtil.getRed`.
fn red(color: u32) -> i32 {
    ((color >> 16) & 0xFF) as i32
}

/// `ColorUtil.getGreen`.
fn green(color: u32) -> i32 {
    ((color >> 8) & 0xFF) as i32
}

/// `ColorUtil.getBlue`.
fn blue(color: u32) -> i32 {
    (color & 0xFF) as i32
}

/// Java's `Math.round(float)`: `floor(x + 0.5)`, not Rust's half-away-from-zero.
fn java_round(value: f32) -> i32 {
    (value + 0.5).floor() as i32
}

/// `ColorUtil.interpolate`: one channel-wise blend of two `0xRRGGBB` colours.
pub fn interpolate(color_start: u32, color_end: u32, offset: f32) -> u32 {
    let red_diff = red(color_end) - red(color_start);
    let green_diff = green(color_end) - green(color_start);
    let blue_diff = blue(color_end) - blue(color_start);

    let new_red = java_round(red(color_start) as f32 + (red_diff as f32 * offset));
    let new_green = java_round(green(color_start) as f32 + (green_diff as f32 * offset));
    let new_blue = java_round(blue(color_start) as f32 + (blue_diff as f32 * offset));

    ((new_red as u32) << 16) | ((new_green as u32) << 8) | new_blue as u32
}

/// `PingColors.computeOffset`, with `Mth.clamp(offset, 0.0F, 1.0F)`.
fn compute_offset(start: i32, end: i32, value: i32) -> f32 {
    let offset = (value - start) as f32 / (end - start) as f32;
    offset.clamp(0.0, 1.0)
}

/// `PingColors.getColorInternal`: the `0xRRGGBB` colour for a latency, grey
/// when it is negative (unknown).
pub fn ping_color_rgb(ping: i32) -> u32 {
    if ping < PING_START {
        return COLOR_GREY;
    }

    if ping < PING_MID {
        return interpolate(
            COLOR_START,
            COLOR_MID,
            compute_offset(PING_START, PING_MID, ping),
        );
    }

    interpolate(
        COLOR_MID,
        COLOR_END,
        compute_offset(PING_MID, PING_END, ping.min(PING_END)),
    )
}

/// `PingColors.getColor`: the `0xAARRGGBB` colour the ping text is drawn in.
pub fn ping_color(ping: i32) -> u32 {
    ping_color_rgb(ping) | ALPHA_MASK
}

/// Java's `Integer.parseInt(s.substring(1), 16)` on an `#RRGGBB` (or shorter,
/// or `#AARRGGBB`) string, then `| ALPHA_MASK` as the original's config load
/// does. `None` where the original's validator refuses the value.
pub fn parse_color(value: &str) -> Option<u32> {
    let digits = value.strip_prefix('#')?;
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let parsed = u32::from_str_radix(digits, 16).ok()?;
    // Java parses into an `int`, so values above `i32::MAX` throw.
    if parsed > i32::MAX as u32 {
        return None;
    }
    Some(parsed | ALPHA_MASK)
}

/// Java's `String.format` for the ping text: `%d` with the latency, `%%` for a
/// literal percent sign, and the `-`, `0` flags and a width on `%d` as Java
/// takes them. A conversion the original would refuse to format is kept as
/// written instead of aborting the draw (see `PARITY.md`).
pub fn format_ping(format: &str, ping: i32) -> String {
    let chars: Vec<char> = format.chars().collect();
    let mut out = String::with_capacity(format.len() + 8);
    let mut index = 0;

    while index < chars.len() {
        let current = chars[index];
        if current != '%' {
            out.push(current);
            index += 1;
            continue;
        }

        let mut cursor = index + 1;
        let mut left_align = false;
        let mut zero_pad = false;
        while cursor < chars.len() && matches!(chars[cursor], '-' | '0') {
            if chars[cursor] == '-' {
                left_align = true;
            } else {
                zero_pad = true;
            }
            cursor += 1;
        }
        let mut width = 0usize;
        while cursor < chars.len() && chars[cursor].is_ascii_digit() {
            width = width
                .saturating_mul(10)
                .saturating_add(chars[cursor] as usize - '0' as usize);
            cursor += 1;
        }

        match chars.get(cursor) {
            // `%%`: a literal percent sign, never a conversion.
            Some('%') if cursor == index + 1 => {
                out.push('%');
                index = cursor + 1;
            }
            Some('d') => {
                let number = ping.to_string();
                let pad = width.saturating_sub(number.chars().count());
                if left_align {
                    out.push_str(&number);
                    out.extend(std::iter::repeat_n(' ', pad));
                } else if zero_pad {
                    // Java writes the sign before the zero padding.
                    if let Some(rest) = number.strip_prefix('-') {
                        out.push('-');
                        out.extend(std::iter::repeat_n('0', pad));
                        out.push_str(rest);
                    } else {
                        out.extend(std::iter::repeat_n('0', pad));
                        out.push_str(&number);
                    }
                } else {
                    out.extend(std::iter::repeat_n(' ', pad));
                    out.push_str(&number);
                }
                index = cursor + 1;
            }
            // A conversion the original cannot format: keep the percent sign
            // and go on, rather than losing the whole draw to an exception.
            _ => {
                out.push('%');
                index += 1;
            }
        }
    }

    out
}

/// The four options of `betterpingdisplay-client.toml`, in the original's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// `autoColorText`: colour the ping by its latency.
    pub auto_color_text: bool,
    /// `renderPingBars`: also draw the vanilla ping bars.
    pub render_ping_bars: bool,
    /// `textColor`, with the original's `ALPHA_MASK` applied.
    pub text_color: u32,
    /// `textFormatString`.
    pub text_format: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_color_text: true,
            render_ping_bars: false,
            text_color: parse_color(DEFAULT_TEXT_COLOR).unwrap_or(0xFFA0_A0A0),
            text_format: DEFAULT_TEXT_FORMAT.to_owned(),
        }
    }
}

impl Settings {
    /// The colour the ping text is drawn in: the latency's own colour when
    /// `autoColorText` is on, else `textColor` (`RenderPingHandler`).
    pub fn text_color_for(&self, ping: i32) -> u32 {
        if self.auto_color_text {
            ping_color(ping)
        } else {
            self.text_color
        }
    }

    /// The width asked of the player list's latency column: the original's
    /// constant `13 + 45`.
    pub fn latency_column_width(&self) -> i32 {
        VANILLA_LATENCY_WIDTH + PLAYER_SLOT_EXTRA_WIDTH
    }

    /// The ping text, right-aligned in a column whose right edge is `right`,
    /// as `RenderPingHandler` places it; shifted left by the bars' width when
    /// they are drawn too.
    pub fn text_left(&self, right: i32, text_width: i32) -> i32 {
        let mut text_x = right - text_width;
        if self.render_ping_bars {
            text_x += PING_TEXT_RENDER_OFFSET;
        }
        text_x
    }
}

/// One listed player's own latency column: the last 13 px of their row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PingRow {
    /// The x the ping text is right-aligned to: one pixel inside the row's
    /// right edge, so the text and its shadow stay on the row.
    pub right: i32,
    /// The top of the row's 9 px band.
    pub top: i32,
    /// The row's first text column, after its face: text never starts left of
    /// this x, so it cannot leave the row on the name's side.
    pub content_left: i32,
}

/// The pinned game's player-list layout (`tab_list::build_layout`): the rows
/// per column, the number of columns, the left edge of the first column and
/// the width of one player's slot.
struct Panel {
    rows: i32,
    left: i32,
    slot_width: i32,
}

fn panel_geometry(slots: i32, max_name: i32, screen_width: i32) -> Option<Panel> {
    if slots <= 0 || screen_width <= PANEL_MARGIN + VANILLA_LATENCY_WIDTH {
        return None;
    }
    let mut rows = slots;
    let mut cols = 1;
    while rows > MAX_ROWS_PER_COL {
        cols += 1;
        rows = (slots + cols - 1) / cols;
    }
    // The game's own line, with 9 px for the face, the widest name and the
    // 13 px latency column in every slot, capped to the screen.
    let slot_width = (cols * (FACE_WIDTH + max_name + VANILLA_LATENCY_WIDTH))
        .min(screen_width - PANEL_MARGIN)
        / cols;
    let left = screen_width / 2 - (slot_width * cols + (cols - 1) * COLUMN_GAP) / 2;
    Some(Panel {
        rows,
        left,
        slot_width,
    })
}

/// One latency column per listed player, in drawn order: `name_widths` holds
/// each entry's drawn name width, on a screen `screen_width` wide, with
/// `header_lines` lines above the list.
///
/// The game gives every row a 13 px latency column at its right end and keeps
/// its own ping icon there. This port cannot widen that column, so each number
/// goes in its own row's column, right-aligned, and is kept inside the row's
/// band. Players past 20 rows wrap into new columns, and each column of players
/// gets its own ping column, as the game lays it out. See `PARITY.md`.
pub fn ping_rows(
    name_widths: &[i32],
    screen_width: i32,
    header_lines: i32,
) -> Option<Vec<PingRow>> {
    let slots = i32::try_from(name_widths.len()).ok()?;
    let max_name = name_widths.iter().copied().max().unwrap_or(0);
    let panel = panel_geometry(slots, max_name, screen_width)?;

    let top = PANEL_TOP
        + if header_lines > 0 {
            header_lines * ROW_HEIGHT + 1
        } else {
            0
        };
    let mut rows = Vec::with_capacity(name_widths.len());
    for index in 0..slots {
        let slot_left = panel.left + (index / panel.rows) * (panel.slot_width + COLUMN_GAP);
        rows.push(PingRow {
            // The game's icon keeps the row's last 11 px (`slot_width - 11` is its left
            // edge); the number ends one pixel before it instead of over it.
            right: slot_left + panel.slot_width - VANILLA_PING_ICON_INSET - PING_TEXT_MARGIN,
            top: top + (index % panel.rows) * ROW_HEIGHT,
            content_left: slot_left + FACE_WIDTH,
        });
    }
    Some(rows)
}

/// The x a ping text of `text_width` starts at: right-aligned in `row`'s
/// latency column, and never left of the row's content edge, so a four-digit
/// ping on a long name still starts inside the row.
pub fn ping_text_x(row: &PingRow, text_width: i32) -> i32 {
    let right_aligned = row.right - text_width.max(0);
    right_aligned.max(row.content_left)
}

/// Whether the game draws the player list this frame, from the pinned build's
/// own rule (`tab_list::visible`): the HUD is shown, the player-list key is
/// held, and a local world with at most one listed player shows no list.
///
/// The rule's last clause has one more case in the game: a `list` scoreboard
/// objective shows the list in a local world too. A mod cannot read that
/// objective on this build, so it is left out; see `PARITY.md`.
pub fn list_visible(hud_visible: bool, key_held: bool, local_world: bool, listed: usize) -> bool {
    hud_visible && key_held && !(local_world && listed <= 1)
}

/// The text the game writes to `config/betterpingdisplay-client.toml` when the
/// file is missing, with the original's comments.
pub fn default_config_text() -> String {
    format!(
        "#The color of the ping display text, written in hex format. Default: {DEFAULT_TEXT_COLOR}\n\
         #Has no effect if 'autoColorText' is set to true\n\
         \n\
         textColor = \"{DEFAULT_TEXT_COLOR}\"\n\
         \n\
         #Customize the display text of the ping display\n\
         #Must contain a '%d', which will be replaced with the ping number\n\
         #Example: '%dms' will transform into '123ms' if the player's ping is 123\n\
         #Default: {DEFAULT_TEXT_FORMAT}\n\
         \n\
         textFormatString = \"{DEFAULT_TEXT_FORMAT}\"\n\
         \n\
         #Whether to also draw the default Minecraft ping bars\n\
         \n\
         renderPingBars = false\n\
         \n\
         #Whether to color a player's ping based on their latency.\n\
         #Example: low latency = green, high latency = red\n\
         #If this setting is true, then the 'textColor' setting is ignored\n\
         \n\
         autoColorText = true\n"
    )
}

/// Drops a TOML comment, keeping `#` inside a quoted string.
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let mut escaped = false;
    for (index, character) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match character {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..index],
            _ => {}
        }
    }
    line
}

/// A TOML basic string's contents when `value` is one, else `None`.
fn unquote(value: &str) -> Option<&str> {
    let inner = value.strip_prefix('"')?.strip_suffix('"')?;
    Some(inner)
}

/// Parses the original's config file. The original's NeoForge validators are
/// kept: a `textColor` without `#` and hex digits, or a `textFormatString`
/// without `%d`, is refused and its default stands. Unknown keys and malformed
/// lines are ignored, as NeoForge's own reader does.
pub fn parse_settings(text: &str) -> Settings {
    let mut settings = Settings::default();

    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();

        match key.trim() {
            "textColor" => {
                if let Some(color) = unquote(value).and_then(parse_color) {
                    settings.text_color = color;
                }
            }
            "textFormatString" => {
                if let Some(format) = unquote(value)
                    && format.contains("%d")
                {
                    settings.text_format = format.to_owned();
                }
            }
            "renderPingBars" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.render_ping_bars = enabled;
                }
            }
            "autoColorText" => {
                if let Some(enabled) = parse_bool(value) {
                    settings.auto_color_text = enabled;
                }
            }
            _ => {}
        }
    }

    settings
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_latency_is_grey() {
        assert_eq!(ping_color(-1), 0xFF53_5353);
        assert_eq!(ping_color(i32::MIN), 0xFF53_5353);
    }

    #[test]
    fn the_three_anchors_are_exact() {
        assert_eq!(ping_color(0), 0xFF00_E676);
        assert_eq!(ping_color(150), 0xFFD6_CD30);
        assert_eq!(ping_color(300), 0xFFE5_3935);
    }

    #[test]
    fn latencies_past_the_end_keep_the_last_colour() {
        assert_eq!(ping_color(301), ping_color(300));
        assert_eq!(ping_color(9_999), 0xFFE5_3935);
    }

    #[test]
    fn the_midpoints_blend_with_javas_rounding() {
        // 75 ms is half way from green to yellow: 230 - 12.5 -> 217.5 -> 218.
        assert_eq!(ping_color_rgb(75), 0x6B_DA_53);
        // 225 ms is half way from yellow to red: 214 + 7.5 -> 221.5 -> 222,
        // 205 - 74 -> 131, 48 + 2.5 -> 50.5 -> 51.
        assert_eq!(ping_color_rgb(225), 0xDE_83_33);
        // Every channel stays inside the byte range.
        for ping in -5..=400 {
            let color = ping_color_rgb(ping);
            assert_eq!(color & 0xFF00_0000, 0, "{ping} ms leaks a high byte");
        }
    }

    #[test]
    fn java_round_rounds_half_up_not_away_from_zero() {
        assert_eq!(java_round(217.5), 218);
        assert_eq!(java_round(212.5), 213);
        assert_eq!(java_round(-0.5), 0);
        assert_eq!(java_round(-1.5), -1);
        assert_eq!(java_round(2.4), 2);
    }

    #[test]
    fn the_default_format_writes_milliseconds() {
        assert_eq!(format_ping(DEFAULT_TEXT_FORMAT, 123), "123ms");
        assert_eq!(format_ping(DEFAULT_TEXT_FORMAT, 0), "0ms");
        assert_eq!(format_ping(DEFAULT_TEXT_FORMAT, -1), "-1ms");
    }

    #[test]
    fn a_format_can_carry_its_own_words() {
        assert_eq!(format_ping("ping: %d ms", 87), "ping: 87 ms");
        assert_eq!(format_ping("%d", 42), "42");
        assert_eq!(format_ping("%d%%", 5), "5%");
        assert_eq!(format_ping("%d%d", 7), "77");
    }

    #[test]
    fn java_width_and_flags_on_the_number_are_kept() {
        assert_eq!(format_ping("%5dms", 42), "   42ms");
        assert_eq!(format_ping("%-5dms", 42), "42   ms");
        assert_eq!(format_ping("%05d", 42), "00042");
        assert_eq!(format_ping("%05d", -42), "-0042");
        assert_eq!(format_ping("%2d", 1234), "1234");
    }

    #[test]
    fn an_unformattable_conversion_keeps_its_text() {
        assert_eq!(format_ping("%sms", 12), "%sms");
        assert_eq!(format_ping("100%% %d", 3), "100% 3");
        assert_eq!(format_ping("trailing %", 3), "trailing %");
    }

    #[test]
    fn the_text_colour_follows_auto_colour() {
        let mut settings = Settings::default();
        assert!(settings.auto_color_text);
        assert_eq!(settings.text_color_for(0), 0xFF00_E676);
        assert_eq!(settings.text_color_for(-1), 0xFF53_5353);

        settings.auto_color_text = false;
        assert_eq!(settings.text_color_for(0), 0xFFA0_A0A0);
        assert_eq!(settings.text_color_for(-1), 0xFFA0_A0A0);
    }

    #[test]
    fn the_column_is_the_originals_58_pixels() {
        assert_eq!(Settings::default().latency_column_width(), 58);
        assert_eq!(Settings::default().text_left(100, 24), 76);
    }

    #[test]
    fn ping_bars_move_the_text_thirteen_pixels_left() {
        let settings = Settings {
            render_ping_bars: true,
            ..Settings::default()
        };
        assert_eq!(settings.text_left(100, 24), 63);
    }

    #[test]
    fn the_colour_parser_accepts_what_the_original_accepts() {
        assert_eq!(parse_color("#A0A0A0"), Some(0xFFA0_A0A0));
        assert_eq!(parse_color("#00e676"), Some(0xFF00_E676));
        // `Integer.parseInt(s.substring(1), 16)` takes any length.
        assert_eq!(parse_color("#F"), Some(0xFF00_000F));
        assert_eq!(parse_color("#FFF"), Some(0xFF00_0FFF));
        // Eight digits overflow Java's `int`, so `Integer.parseInt` throws and
        // the original's validator refuses the value.
        assert_eq!(parse_color("#FFA0A0A0"), None);
        assert_eq!(parse_color("A0A0A0"), None);
        assert_eq!(parse_color("#"), None);
        assert_eq!(parse_color("#GGGGGG"), None);
        assert_eq!(parse_color("#FFFFFFFFF"), None);
    }

    #[test]
    fn the_default_file_reads_back_as_the_defaults() {
        let text = default_config_text();
        assert_eq!(parse_settings(&text), Settings::default());
        assert!(text.contains("textColor = \"#A0A0A0\""));
        assert!(text.contains("textFormatString = \"%dms\""));
        assert!(text.contains("renderPingBars = false"));
        assert!(text.contains("autoColorText = true"));
    }

    #[test]
    fn every_option_is_read() {
        let text = "textColor = \"#FF0000\"\ntextFormatString = \"%d ms\"\nrenderPingBars = true\nautoColorText = false\n";
        let settings = parse_settings(text);
        assert_eq!(settings.text_color, 0xFFFF_0000);
        assert_eq!(settings.text_format, "%d ms");
        assert!(settings.render_ping_bars);
        assert!(!settings.auto_color_text);
    }

    #[test]
    fn a_refused_value_keeps_its_default() {
        let text = "textColor = \"red\"\ntextFormatString = \"ping\"\nrenderPingBars = yes\nautoColorText = 1\n#textFormatString = \"%d comment\"\n";
        assert_eq!(parse_settings(text), Settings::default());
    }

    #[test]
    fn comments_and_spacing_do_not_confuse_the_reader() {
        let text = "  # a comment\n\ttextFormatString   =   \"%dms (%d)\"  # trailing\ntextColor = \"#123456\"\n";
        let settings = parse_settings(text);
        assert_eq!(settings.text_format, "%dms (%d)");
        assert_eq!(settings.text_color, 0xFF12_3456);
    }

    #[test]
    fn a_hash_inside_a_format_string_survives() {
        let text = "textFormatString = \"%d#ms\"\n";
        assert_eq!(parse_settings(text).text_format, "%d#ms");
    }

    #[test]
    fn text_origins_land_on_whole_device_pixels() {
        // At GUI scale 2 a device pixel is half a GUI pixel.
        assert_eq!(snap_to_device(12.25, 2), 12.5);
        assert_eq!(snap_to_device(12.1, 2), 12.0);
        // A whole pixel stays where it is at every scale.
        assert_eq!(snap_to_device(7.0, 3), 7.0);
        // 150% of a 9 px row starts 2.25 px above it, at 7.75: the nearer half pixel at scale 2
        // is 8.0, and the nearer whole pixel at scale 1 is also 8.0.
        assert_eq!(snap_to_device(text_top(10, 1.5), 2), 8.0);
        assert_eq!(snap_to_device(text_top(10, 1.5), 1), 8.0);
        // No scale known still leaves whole GUI pixels.
        assert_eq!(snap_to_device(3.4, 0), 3.0);
    }

    fn rows_for(name_widths: &[i32], screen_width: i32, header_lines: i32) -> Vec<PingRow> {
        ping_rows(name_widths, screen_width, header_lines).expect("a ping row per player")
    }

    #[test]
    fn one_player_gets_the_last_pixels_of_its_row() {
        // Slot 9 + 40 + 13 = 62 wide, centred on an 800 px screen.
        let rows = rows_for(&[40], 800, 0);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].top, 10);
        assert_eq!(rows[0].content_left, 378);
        // The row ends at 369 + 62 = 431; the game's ping icon keeps the last 11 px
        // and the text stops one pixel before it.
        assert_eq!(rows[0].right, 419);
    }

    #[test]
    fn a_header_pushes_the_rows_down() {
        let rows = rows_for(&[40, 40], 800, 2);
        // Two lines of 9 px, plus one pixel of padding.
        assert_eq!(rows.iter().map(|row| row.top).collect::<Vec<_>>(), [29, 38]);
    }

    #[test]
    fn a_four_digit_ping_on_a_long_name_stays_inside_its_row() {
        // `1234ms` is about 36 px on the game's font, well past the 13 px
        // column, so the clamp and the row's own edges both matter.
        let rows = rows_for(&[120, 40, 90], 800, 0);
        for row in &rows {
            let width = 36;
            let x = ping_text_x(row, width);
            assert!(
                x >= row.content_left,
                "text starts left of the row: {row:?}"
            );
            assert!(x + width <= row.right, "text leaves the row: {row:?}");
        }
    }

    #[test]
    fn the_text_is_right_aligned_in_the_latency_column() {
        let row = rows_for(&[40], 800, 0)[0];
        // A 30 px text ends at `right`, so it starts 30 px left of it.
        assert_eq!(ping_text_x(&row, 30), row.right - 30);
        // A text wider than the row's content starts at the row's content edge.
        assert_eq!(ping_text_x(&row, 400), row.content_left);
    }

    #[test]
    fn past_twenty_players_every_column_has_its_own_ping_column() {
        let rows = rows_for(&[40; 25], 800, 0);
        assert_eq!(rows.len(), 25);
        // 13 rows in each of 2 columns.
        assert_eq!(rows[0].top, 10);
        assert_eq!(rows[12].top, 10 + 12 * 9);
        assert_eq!(rows[13].top, 10);
        // The second column of players starts 5 px right of the first.
        assert_eq!(rows[0].right, 386);
        assert_eq!(rows[13].right, 453);
    }

    #[test]
    fn no_two_numbers_share_a_place_on_a_full_list() {
        // The overlay draws at most 80 players: 4 columns of 20 rows.
        let rows = rows_for(&[40; 80], 800, 0);
        assert_eq!(rows.len(), 80);
        let mut places: Vec<(i32, i32)> = rows.iter().map(|row| (row.right, row.top)).collect();
        places.sort_unstable();
        places.dedup();
        assert_eq!(places.len(), 80, "two numbers land on the same spot");
        assert_eq!(rows[0].right, 319);
        assert_eq!(rows[79].right, 520);
        assert_eq!(rows[79].top, 10 + 19 * 9);
    }

    #[test]
    fn the_ping_column_stays_on_a_narrow_screen() {
        // A wide list on a narrow screen cannot push the column off the edge.
        let rows = rows_for(&[200; 5], 400, 0);
        for row in &rows {
            assert!(row.right <= 398, "column off the screen: {row:?}");
            assert!(row.content_left >= 0);
        }
    }

    #[test]
    fn no_players_and_no_room_have_no_column() {
        assert!(ping_rows(&[], 800, 0).is_none());
        assert!(ping_rows(&[40], 60, 0).is_none());
    }

    #[test]
    fn every_size_option_has_its_scale_and_a_bad_one_keeps_100_percent() {
        assert_eq!(text_scale(0), 0.5);
        assert_eq!(text_scale(1), 0.75);
        assert_eq!(text_scale(2), 1.0);
        assert_eq!(text_scale(3), 1.25);
        assert_eq!(text_scale(4), 1.5);
        assert_eq!(text_scale(5), 1.0);
        assert_eq!(text_scale(u32::MAX), 1.0);
    }

    #[test]
    fn a_smaller_text_stays_centred_on_its_row() {
        assert_eq!(text_top(10, 1.0), 10.0);
        assert_eq!(text_top(10, 0.5), 12.25);
        assert_eq!(text_top(10, 1.5), 7.75);
    }

    #[test]
    fn a_smaller_text_starts_further_right_and_frees_the_name() {
        let row = &rows_for(&[40], 800, 0)[0];
        // Half the width starts 18 px right of the full text, so it leaves that
        // much more room to a long name beside it.
        let full = ping_text_x(row, 36);
        let half = ping_text_x(row, 18);
        assert_eq!(half - full, 18);
        assert!(half >= row.content_left);
    }

    #[test]
    fn the_ping_column_follows_the_player_list() {
        // The list is shown: numbers on.
        assert!(list_visible(true, true, false, 12));
        // The key is not held: the list is not shown, so neither is the column.
        assert!(!list_visible(true, false, false, 12));
        // F1: the game hides the layer.
        assert!(!list_visible(false, true, false, 12));
        // A local world with one player draws no list, whatever the key says.
        assert!(!list_visible(true, true, true, 1));
        // A local world with a guest does draw it.
        assert!(list_visible(true, true, true, 2));
        // A server always draws it.
        assert!(list_visible(true, true, false, 1));
    }

    /// The fields `horizon-mod.toml` may hold, from the pinned build's schema:
    /// `crates/horizon-mod-package/src/manifest.rs`, `struct Manifest`, which
    /// is `deny_unknown_fields`. A field this build does not know refuses the
    /// whole mod, so an unknown one must fail here first.
    const MANIFEST_FIELDS: &[&str] = &[
        "id",
        "name",
        "version",
        "description",
        "authors",
        "license",
        "license_url",
        "credits",
        "homepage",
        "issues",
        "api",
        "side",
        "capabilities",
        "namespaces",
        "dependencies",
        "incompatible",
        "discouraged",
        "load_before",
        "jar",
        "native",
        "wasm",
        "wasm_memory_mib",
        "internals",
        "properties",
    ];

    /// The keys of the manifest's top level, left of the first table header.
    fn manifest_top_level_keys(text: &str) -> Vec<String> {
        let mut keys = Vec::new();
        let mut in_table = false;
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') {
                in_table = true;
                continue;
            }
            if in_table {
                continue;
            }
            if let Some((key, _)) = line.split_once('=') {
                keys.push(key.trim().to_owned());
            }
        }
        keys
    }

    fn manifest() -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("horizon-mod.toml");
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
    }

    #[test]
    fn the_manifest_holds_only_fields_the_pinned_schema_knows() {
        let text = manifest();
        let keys = manifest_top_level_keys(&text);
        assert!(!keys.is_empty(), "no top-level key read from the manifest");
        for key in &keys {
            assert!(
                MANIFEST_FIELDS.contains(&key.as_str()),
                "horizon-mod.toml: unknown field `{key}`; this build accepts {MANIFEST_FIELDS:?}"
            );
        }
        // `ported_from` is a newer schema's field, and this build refuses it.
        assert!(!keys.iter().any(|key| key == "ported_from"));
        for required in ["id", "name", "version", "api", "capabilities"] {
            assert!(
                keys.iter().any(|key| key == required),
                "horizon-mod.toml: missing `{required}`"
            );
        }
    }

    #[test]
    fn the_manifest_version_matches_the_crate() {
        let text = manifest();
        let version = text
            .lines()
            .find_map(|line| line.strip_prefix("version = "))
            .map(|value| value.trim().trim_matches('"'))
            .expect("a version line");
        assert_eq!(version, env!("CARGO_PKG_VERSION"));
        assert!(text.contains("id = \"betterpingdisplay\""));
    }
}
