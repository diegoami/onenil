//! [derived] T51 cell compositions, replacement font and independent vector primitives.
use crate::{
    controller::{Controller, Screen},
    editor::{Location, Panel},
};
use fontdue::{Font, FontSettings};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::HashMap, path::Path};
pub const WIDTH: usize = 720;
pub const HEIGHT: usize = 400;
const GROUND: u32 = 0x002800;
const TEXT: u32 = 0xaaaaaa;
const CYAN: u32 = 0x55ffff;
type Cell = (char, u32, u32);
#[derive(Deserialize)]
struct Labels {
    positions: Vec<String>,
    role_glyphs: Vec<String>,
    instructions: Vec<Vec<String>>,
    goalkeeper_position: Vec<String>,
    goalkeeper_passing: Vec<String>,
}
#[derive(Deserialize)]
struct Assets {
    screens: HashMap<String, Vec<Cell>>,
}
pub struct Renderer {
    pub pixels: Vec<u32>,
    /// [review #176 F2] The last drawn 80x25 character grid, an observable of
    /// what the screens actually show (tests and diagnostics read it through
    /// [`Renderer::screen_text`]).
    grid: Vec<char>,
    font: Font,
    glyphs: HashMap<char, (fontdue::Metrics, Vec<u8>)>,
    assets: Assets,
    labels: Labels,
    initial: onenil_campaign::Campaign,
    league: onenil_campaign::league_display::LeagueDisplay,
}
impl Renderer {
    /// The drawn screen as text, one 80-column line per row.
    pub fn screen_text(&self) -> String {
        (0..25)
            .map(|y| (0..80).map(|x| self.grid[y * 80 + x]).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn new(font: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(font).map_err(|e| e.to_string())?;
        if format!("{:x}", Sha256::digest(&bytes))
            != "c99fb740581471c2bd239a200c9f7a6c12f60a7099b0f0af795e405281bc2c5f"
        {
            return Err("replacement font digest differs".into());
        }
        Ok(Self {
            pixels: vec![GROUND; WIDTH * HEIGHT],
            grid: vec![' '; 80 * 25],
            glyphs: HashMap::new(),
            font: Font::from_bytes(bytes, FontSettings::default()).map_err(|e| e.to_string())?,
            assets: serde_json::from_str(include_str!("../assets/cells.json"))
                .map_err(|e| e.to_string())?,
            labels: serde_json::from_str(include_str!("../assets/campaign-labels.json"))
                .map_err(|e| e.to_string())?,
            initial: onenil_campaign::Campaign::initial()?,
            league: onenil_campaign::league_display::league_display()?,
        })
    }
    fn pixel(&mut self, x: i32, y: i32, color: u32) {
        if x >= 0 && y >= 0 && x < WIDTH as i32 && y < HEIGHT as i32 {
            self.pixels[y as usize * WIDTH + x as usize] = color;
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for py in y..y + h {
            for px in x..x + w {
                self.pixel(px, py, color);
            }
        }
    }
    fn line(&mut self, x: i32, y: i32, ex: i32, ey: i32, color: u32) {
        let steps = (ex - x).abs().max((ey - y).abs()).max(1);
        for i in 0..=steps {
            self.pixel(x + (ex - x) * i / steps, y + (ey - y) * i / steps, color);
        }
    }
    fn cell(&mut self, x: usize, y: usize, ch: char, fg: u32, bg: u32) {
        if x < 80 && y < 25 {
            self.grid[y * 80 + x] = ch;
        }
        let (px, py) = (x as i32 * 9, y as i32 * 16);
        self.rect(px, py, 9, 16, bg);
        let all = "─│┌┐└┘├┤┬┴┼═║╔╗╚╝╠╣╦╩╬";
        if let Some(i) = all.chars().position(|c| c == ch) {
            let arms = [
                "LR", "UD", "RD", "LD", "RU", "LU", "URD", "ULD", "LRD", "LRU", "ULRD",
            ][i % 11];
            for arm in arms.chars() {
                for off in if i >= 11 { vec![-1, 1] } else { vec![0] } {
                    let (ex, ey) = match arm {
                        'L' => (0, 8),
                        'R' => (9, 8),
                        'U' => (4, 0),
                        _ => (4, 16),
                    };
                    let (dx, dy) = if arm == 'U' || arm == 'D' {
                        (off, 0)
                    } else {
                        (0, off)
                    };
                    self.line(px + 4 + dx, py + 8 + dy, px + ex + dx, py + ey + dy, fg);
                }
            }
            return;
        }
        match ch {
            '■' => {
                self.rect(px + 2, py + 4, 5, 7, fg);
                return;
            }
            '▀' => {
                self.rect(px, py, 9, 8, fg);
                return;
            }
            '▄' => {
                self.rect(px, py + 8, 9, 8, fg);
                return;
            }
            '█' => {
                self.rect(px, py, 9, 16, fg);
                return;
            }
            '▌' => {
                self.rect(px, py, 5, 16, fg);
                return;
            }
            '▐' => {
                self.rect(px + 4, py, 5, 16, fg);
                return;
            }
            ' ' => return,
            _ => (),
        }
        let (m, bitmap) = self
            .glyphs
            .entry(ch)
            .or_insert_with(|| self.font.rasterize(ch, 16.0))
            .clone();
        let ascent = self
            .font
            .horizontal_line_metrics(16.0)
            .map_or(12.0, |m| m.ascent)
            .round() as i32;
        for gy in 0..m.height {
            for gx in 0..m.width {
                // [designed:T70] Keep the font's native columns. Stretching eight
                // source columns onto nine left gaps and split vertical strokes.
                let tx = gx as i32 + m.xmin;
                let ty = ascent - m.height as i32 - m.ymin + gy as i32;
                if (0..9).contains(&tx) && (0..16).contains(&ty) {
                    let color = if bitmap[gy * m.width + gx] >= 128 {
                        fg
                    } else {
                        bg
                    };
                    self.pixel(px + tx, py + ty, color);
                }
            }
        }
    }
    fn pitch_glyph(&mut self, px: i32, py: i32, ch: char, color: u32) {
        let (m, bitmap) = self
            .glyphs
            .entry(ch)
            .or_insert_with(|| self.font.rasterize(ch, 16.0))
            .clone();
        let ascent = self
            .font
            .horizontal_line_metrics(16.0)
            .map_or(12.0, |m| m.ascent)
            .round() as i32;
        for gy in 0..m.height {
            for gx in 0..m.width {
                let x = gx as i32 + m.xmin;
                let y = ascent - m.height as i32 - m.ymin + gy as i32;
                if (0..9).contains(&x) && (0..16).contains(&y) && bitmap[gy * m.width + gx] >= 128 {
                    self.pixel(px + x, py + y, color);
                }
            }
        }
    }
    /// [designed] Independent standard text colours; no game palette asset.
    fn marker_color(attribute: u16) -> u32 {
        const COLORS: [u32; 16] = [
            0x000000, 0x0000aa, 0x00aa00, 0x00aaaa, 0xaa0000, 0xaa00aa, 0xaa5500, 0xaaaaaa,
            0x555555, 0x5555ff, 0x55ff55, 0x55ffff, 0xff5555, 0xff55ff, 0xffff55, 0xffffff,
        ];
        COLORS[usize::from(attribute & 15)]
    }
    fn text(&mut self, x: usize, y: usize, text: &str, fg: u32, bg: u32, width: usize) {
        let chars: Vec<_> = text.chars().collect();
        for i in 0..width.min(80 - x) {
            self.cell(x + i, y, chars.get(i).copied().unwrap_or(' '), fg, bg);
        }
    }
    fn sheet(&mut self, name: &str) {
        let cells = self.assets.screens[name].clone();
        for (i, (ch, fg, bg)) in cells.into_iter().enumerate() {
            self.cell(i % 80, i / 80, ch, fg, bg);
        }
    }
    fn roster_row(i: usize) -> usize {
        i + 1 + usize::from(i >= 11) + usize::from(i >= 14)
    }
    fn roster(&mut self, c: &Controller, x: usize) {
        let reserve = matches!(c.editor.selected, Location::Reserve(_));
        self.text(
            x,
            0,
            if reserve { " RESERVES" } else { " FIRST TEAM" },
            CYAN,
            GROUND,
            14,
        );
        for i in 0..20 {
            let row = if reserve { i + 1 } else { Self::roster_row(i) };
            let id = if reserve {
                c.editor.campaign.club.reserves[i]
            } else {
                c.editor.campaign.club.first_team[i]
            };
            let selected = c.editor.selected
                == if reserve {
                    Location::Reserve(i)
                } else {
                    Location::First(i)
                };
            let (fg, bg) = if selected {
                (GROUND, TEXT)
            } else {
                (TEXT, GROUND)
            };
            let name = id
                .and_then(|id| c.editor.player(id))
                .map(|p| p.name.as_str())
                .unwrap_or("");
            self.text(x, row, &format!(" {name}"), fg, bg, 14);
            let role = id
                .and_then(|id| c.editor.player(id))
                .map(|p| {
                    self.labels.role_glyphs[p.current_position as usize]
                        .chars()
                        .next()
                        .unwrap_or('?')
                })
                .unwrap_or(' ');
            self.cell(x + 15, row, role, TEXT, GROUND);
        }
    }
    /// [designed:T80] The week's cash flow, from the pinned research receipt.
    /// [review #176 F4] Every category the original shows renders, including
    /// the non-zero Ground maintenance, so the displayed outgoings visibly
    /// reconcile with TOTAL OUT; the funds and overdraft lines render too.
    fn cash_flow(&mut self, c: &Controller) {
        self.pixels.fill(GROUND);
        self.text(2, 1, "CASH FLOW FOR Blackburn R----", CYAN, GROUND, 60);
        let receipt = crate::week::WeekReceipt::for_campaign(&c.editor.campaign);
        let cash = receipt.cash;
        if c.editor.campaign.second_fixture.is_some() || crate::week::is_league(&c.editor.campaign)
        {
            // [confirmed:archaeology 788b833 T93, CASH FLOW stage] All of this
            // week's categories, including zeros; totals are receipt values.
            self.text(4, 3, "Cash in", CYAN, GROUND, 30);
            self.text(42, 3, "Cash out", CYAN, GROUND, 30);
            let incoming = [
                ("Gate receipts", cash.gate_receipts),
                ("Prize money", cash.prize_money),
                ("TV coverage", cash.tv_coverage),
                ("Radio coverage", cash.radio_coverage),
                ("Players sold", cash.players_sold),
                ("Sponsorship", cash.sponsorship),
                ("Directors hand-out", cash.directors_handout),
            ];
            let outgoing = [
                ("Player salaries", cash.player_salaries),
                ("Win bonuses", cash.win_bonuses),
                ("Staff salaries", cash.staff_salaries),
                ("Ground maintenance", cash.ground_maintenance),
                ("Players bought", cash.players_bought),
                ("Contracts", cash.contracts),
                ("Interest", cash.interest),
                ("Sundries", cash.sundries),
            ];
            for (column, rows) in [(4, incoming.as_slice()), (42, outgoing.as_slice())] {
                for (i, (label, value)) in rows.iter().enumerate() {
                    self.text(column, 5 + i, label, TEXT, GROUND, 22);
                    self.text(column + 24, 5 + i, &Self::grouped(*value), TEXT, GROUND, 10);
                }
            }
            for (x, y, label, value) in [
                (4, 14, "TOTAL IN", cash.total_in),
                (42, 14, "TOTAL OUT", cash.total_out),
                (4, 17, "Club funds", cash.after),
                (42, 17, "Overdraft facility", cash.overdraft_facility),
            ] {
                self.text(x, y, label, CYAN, GROUND, 22);
                self.text(x + 24, y, &Self::grouped(value), TEXT, GROUND, 10);
            }
            self.text(2, 21, "Space: transfer news", TEXT, GROUND, 76);
            return;
        }
        self.text(4, 3, "Cash in", CYAN, GROUND, 20);
        self.text(6, 4, "Gate receipts", TEXT, GROUND, 30);
        self.text(38, 4, &Self::grouped(cash.gate_receipts), TEXT, GROUND, 12);
        self.text(6, 5, "Prize money", TEXT, GROUND, 30);
        self.text(38, 5, &Self::grouped(cash.prize_money), TEXT, GROUND, 12);
        self.text(4, 6, "TOTAL IN", CYAN, GROUND, 20);
        self.text(38, 6, &Self::grouped(cash.total_in), TEXT, GROUND, 12);
        self.text(4, 8, "Cash out", CYAN, GROUND, 20);
        self.text(6, 9, "Player salaries", TEXT, GROUND, 30);
        self.text(
            38,
            9,
            &Self::grouped(cash.player_salaries),
            TEXT,
            GROUND,
            12,
        );
        self.text(6, 10, "Win bonuses", TEXT, GROUND, 30);
        self.text(38, 10, &Self::grouped(cash.win_bonuses), TEXT, GROUND, 12);
        self.text(6, 11, "Staff salaries", TEXT, GROUND, 30);
        self.text(
            38,
            11,
            &Self::grouped(cash.staff_salaries),
            TEXT,
            GROUND,
            12,
        );
        self.text(6, 12, "Ground maintenance", TEXT, GROUND, 30);
        self.text(
            38,
            12,
            &Self::grouped(cash.ground_maintenance),
            TEXT,
            GROUND,
            12,
        );
        self.text(4, 13, "TOTAL OUT", CYAN, GROUND, 20);
        self.text(38, 13, &Self::grouped(cash.total_out), TEXT, GROUND, 12);
        self.text(4, 15, "Club funds", CYAN, GROUND, 30);
        self.text(38, 15, &Self::grouped(cash.after), TEXT, GROUND, 12);
        self.text(4, 16, "Overdraft facility", CYAN, GROUND, 30);
        self.text(
            38,
            16,
            &Self::grouped(cash.overdraft_facility),
            TEXT,
            GROUND,
            12,
        );
        self.text(2, 18, "Space: transfer news", TEXT, GROUND, 76);
    }
    /// Grouped decimal digits, as the original's money cells show them.
    fn grouped(n: i32) -> String {
        let digits = n.abs().to_string();
        let mut out = String::new();
        for (i, ch) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(ch);
        }
        if n < 0 {
            out.insert(0, '-');
        }
        out
    }
    /// [designed:T80] The week's transfer news rows, from the pinned receipt.
    fn transfer_news(&mut self, c: &Controller) {
        self.pixels.fill(GROUND);
        self.text(2, 1, "TRANSFER NEWS", CYAN, GROUND, 60);
        let receipt = crate::week::WeekReceipt::for_campaign(&c.editor.campaign);
        self.text(4, 4, "PLAYER", CYAN, GROUND, 16);
        self.text(22, 4, "FROM", CYAN, GROUND, 16);
        self.text(40, 4, "TO", CYAN, GROUND, 16);
        for (i, transfer) in receipt.transfer_rows.iter().enumerate() {
            let row = 6 + i;
            self.text(4, row, &transfer.player, TEXT, GROUND, 18);
            self.text(22, row, &transfer.from, TEXT, GROUND, 17);
            self.text(40, row, &transfer.to, TEXT, GROUND, 17);
        }
        // [review #176 F3] The footer advertises only what the screen does:
        // F7 saves from the management menu, not here.
        self.text(2, 24, "Space: management menu", TEXT, GROUND, 76);
    }
    /// [designed:T78] The interval squad view over the engine-owned snapshot:
    /// W028 pick/put-here keys, readable refusals, nothing writable.
    fn match_squad(&mut self, c: &Controller) {
        self.pixels.fill(GROUND);
        self.match_header(c);
        self.text(2, 6, "FIRST TEAM", CYAN, GROUND, 14);
        self.text(42, 6, "BENCH", CYAN, GROUND, 14);
        let Some(selection) = c.squad.as_ref() else {
            return;
        };
        let Some(playback) = c.interval_playback.as_ref() else {
            return;
        };
        let snapshot = &playback.timeline.snapshot;
        for i in 0..20usize {
            let (x, row) = if i < 11 { (2, 8 + i) } else { (42, 8 + i - 11) };
            let id = snapshot.roster.get(i).copied().unwrap_or(0);
            let player = if id == 0 {
                None
            } else {
                c.editor.player(u16::try_from(id).unwrap_or(u16::MAX))
            };
            let name = player.map(|p| p.name.as_str()).unwrap_or("");
            let role = player
                .map(|p| {
                    self.labels.role_glyphs[p.current_position as usize]
                        .chars()
                        .next()
                        .unwrap_or('?')
                })
                .unwrap_or(' ');
            let picked = selection.picked == Some(i);
            let (fg, bg) = if selection.highlight == i {
                (GROUND, TEXT)
            } else {
                (TEXT, GROUND)
            };
            let marker = if picked { "> " } else { "  " };
            self.text(x, row, &format!("{marker}{name}"), fg, bg, 18);
            self.cell(x + 16, row, role, fg, bg);
        }
        self.text(
            42,
            20,
            &format!("Remaining subs {}", snapshot.remaining_subs),
            TEXT,
            GROUND,
            20,
        );
        if selection.picked.is_some() {
            self.text(2, 21, "PUT HERE: choose a bench player", CYAN, GROUND, 40);
        } else {
            self.text(2, 21, "Pick the player to replace", TEXT, GROUND, 40);
        }
        self.text(
            2,
            24,
            "Up/Down: move   Left/Right: panes   Enter: pick / put here   Esc: cancel",
            TEXT,
            GROUND,
            76,
        );
    }
    pub fn instruction_text(
        &self,
        c: &Controller,
        player: &onenil_campaign::Player,
        row: usize,
    ) -> String {
        let explicit = player.individual_instructions & (1 << (row + 4)) != 0;
        let bits = if explicit {
            player.individual_instructions
        } else {
            c.editor.campaign.club.team_instructions
        };
        let choice = usize::from(bits & (1 << row) != 0);
        let table = if player.current_position == 0 && row == 0 {
            &self.labels.goalkeeper_position
        } else if player.current_position == 0 && row == 2 {
            &self.labels.goalkeeper_passing
        } else {
            &self.labels.instructions[row]
        };
        format!("{}{}", table[choice], if explicit { " P" } else { "" })
    }
    fn players(&mut self, c: &Controller) {
        let player = c.editor.card().and_then(|id| c.editor.player(id));
        let unchanged = !c.editor.campaign.is_original_world()
            && player.is_some_and(|p| self.initial.players.iter().any(|original| p == original))
            && c.editor.campaign.club.team_instructions == self.initial.club.team_instructions;
        let name = if unchanged {
            match (c.editor.card(), c.editor.panel) {
                (Some(2581), Panel::Skills) => Some("skills"),
                (Some(2581), Panel::Details) => Some("details"),
                (Some(2582), Panel::Skills) => Some("pearce-skills"),
                (Some(2582), Panel::Details) => Some("pearce-details"),
                (Some(2598), Panel::Details) => Some("mimms-details"),
                _ => None,
            }
        } else {
            None
        };
        self.sheet(name.unwrap_or(if c.editor.panel == Panel::Details {
            "details"
        } else {
            "skills"
        }));
        if name.is_none() {
            // [derived] Keep original card borders; remove uncaptured values before drawing
            // the owned identity/position/instruction fields in their original grouping.
            let sheet = if c.editor.panel == Panel::Details {
                "details"
            } else {
                "skills"
            };
            let cells = self.assets.screens[sheet].clone();
            for (i, (ch, fg, _)) in cells.into_iter().enumerate() {
                if i % 80 < 54 && i / 80 < 24 {
                    let border = "─│┌┐└┘├┤┬┴┼═║╔╗╚╝╠╣╦╩╬".contains(ch);
                    self.cell(i % 80, i / 80, if border { ch } else { ' ' }, fg, GROUND);
                }
            }
            self.text(
                2,
                0,
                if c.editor.panel == Panel::Details {
                    "PLAYER DETAILS"
                } else {
                    "PLAYER SKILLS"
                },
                CYAN,
                GROUND,
                18,
            );
            if let Some(player) = player {
                self.text(2, 1, &player.name, TEXT, GROUND, 16);
                self.text(18, 1, &format!("Age {}", player.age), TEXT, GROUND, 8);
                self.text(
                    26,
                    1,
                    &format!("Team {}", c.editor.campaign.club.name),
                    TEXT,
                    GROUND,
                    27,
                );
                self.text(
                    2,
                    2,
                    &format!(
                        "Pos. {}",
                        self.labels.positions[player.current_position as usize]
                    ),
                    TEXT,
                    GROUND,
                    24,
                );
                self.text(
                    26,
                    2,
                    &format!(
                        "1st pos {}",
                        self.labels.positions[player.club_position as usize]
                    ),
                    TEXT,
                    GROUND,
                    27,
                );
                self.text(
                    2,
                    5,
                    "Remaining player data not yet decoded",
                    TEXT,
                    GROUND,
                    49,
                );
                if c.editor.panel == Panel::Details {
                    for (i, label) in ["Positioning", "Possession", "Passing", "Tackling"]
                        .iter()
                        .enumerate()
                    {
                        self.text(2, 13 + i, label, TEXT, GROUND, 15);
                        self.text(
                            18,
                            13 + i,
                            &self.instruction_text(c, player, i),
                            TEXT,
                            GROUND,
                            18,
                        );
                    }
                    self.text(2, 17, "Mark", TEXT, GROUND, 15);
                    self.text(18, 17, "unavailable", TEXT, GROUND, 18);
                }
            }
            self.text(
                2,
                23,
                if c.editor.panel == Panel::Skills {
                    "INS-Details"
                } else {
                    "INS-Player skills"
                },
                0xffff55,
                GROUND,
                25,
            );
        }
        if matches!(c.editor.selected, Location::Reserve(_)) {
            // Reserve rows have no first-XI/substitute dividers. New vector rules preserve the
            // original list grouping without carrying stale FIRST TEAM section labels.
            self.rect(513, 0, 162, 376, GROUND);
            for (x, y, ex, ey) in [
                (513, 8, 666, 8),
                (513, 375, 666, 375),
                (513, 8, 513, 375),
                (666, 8, 666, 375),
                (648, 8, 648, 375),
            ] {
                self.line(x, y, ex, ey, TEXT);
            }
        }
        self.roster(c, 58);
        if c.editor.carried_player().is_some() {
            self.text(
                0,
                24,
                "PUT HERE                 Enter-place   Esc-cancel",
                CYAN,
                GROUND,
                80,
            );
        }
        if c.screen == Screen::Options {
            self.control_region("player-options");
            if let Some(player) = player {
                self.text(59, 2, &player.name, TEXT, GROUND, 18);
            }
            let options = [
                "Reposition",
                "Club position",
                "Sell",
                "Take off T.M",
                "Change tactics",
                "New contract",
                "Fire",
                "Continue",
            ];
            for (i, label) in options.iter().enumerate() {
                self.text(
                    58,
                    5 + i * 2,
                    &format!(" {label}"),
                    if i == c.option { GROUND } else { TEXT },
                    if i == c.option { TEXT } else { GROUND },
                    17,
                );
                self.cell(
                    76,
                    5 + i * 2,
                    if c.option_available(i) { '√' } else { 'x' },
                    0xffff55,
                    GROUND,
                );
            }
        } else if c.screen == Screen::Instructions {
            self.control_region("player-instructions");
            if let Some(player) = player {
                for (i, label) in ["Positioning", "Possession", "Passing", "Tackling"]
                    .iter()
                    .enumerate()
                {
                    self.text(
                        2,
                        13 + i,
                        &format!("{label:15} {}", self.instruction_text(c, player, i)),
                        if c.instruction == i { GROUND } else { TEXT },
                        if c.instruction == i { TEXT } else { GROUND },
                        34,
                    );
                }
                // [confirmed] S025 displays a fifth row; [designed] Mark editing is unavailable.
                self.text(2, 17, "Mark", TEXT, GROUND, 15);
                self.text(18, 17, "unavailable", TEXT, GROUND, 18);
            }
        }
    }
    /// [derived] Only the original right control grouping; the card is owned live state.
    fn control_region(&mut self, name: &str) {
        let cells = self.assets.screens[name].clone();
        for (i, (ch, fg, bg)) in cells.into_iter().enumerate() {
            if i % 80 >= 56 {
                self.cell(i % 80, i / 80, ch, fg, bg);
            }
        }
    }

    fn team_panel(&mut self, c: &Controller) {
        self.text(22, 0, &c.editor.campaign.club.name, TEXT, GROUND, 15);
        if c.editor.campaign.is_original_world()
            || c.editor.campaign.club.first_team != self.initial.club.first_team
            || c.editor.campaign.players != self.initial.players
            || c.editor.campaign.club.team_instructions != self.initial.club.team_instructions
        {
            self.rect(21 * 9, 16, 33 * 9, 14 * 16, GROUND);
            self.text(22, 3, "Team averages pending", TEXT, GROUND, 30);
            self.text(22, 5, "for this selection", TEXT, GROUND, 30);
        }
        for i in 0..8 {
            let choice = usize::from(c.editor.campaign.club.team_instructions & (1 << i) != 0);
            let label = self.labels.instructions[i][choice].clone();
            let start = 53 - label.len();
            self.text(start, 15 + i, &label, TEXT, GROUND, label.len());
        }
    }
    fn match_header(&mut self, c: &Controller) {
        self.rect(0, 0, 720, 80, GROUND);
        if let Some(p) = c.match_view() {
            self.text(1, 0, &p.club_names[0].to_uppercase(), TEXT, GROUND, 16);
            self.text(1, 2, &p.club_names[1].to_uppercase(), TEXT, GROUND, 16);
            self.text(17, 0, &p.view().score[0].to_string(), CYAN, GROUND, 2);
            self.text(17, 2, &p.view().score[1].to_string(), CYAN, GROUND, 2);
            self.text(
                23,
                1,
                &format!("{:02} min", p.view().clock),
                CYAN,
                GROUND,
                14,
            );
            let lines = wrapped(
                &p.events
                    .iter()
                    .rev()
                    .take(3)
                    .rev()
                    .map(|e| e.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" "),
                37,
            );
            for (i, line) in lines
                .iter()
                .rev()
                .take(4)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .enumerate()
            {
                self.text(43, i, line, TEXT, GROUND, 37);
            }
        }
    }
    fn match_view(&mut self, c: &Controller) {
        self.pixels.fill(GROUND);
        self.match_header(c);
        if c.screen == Screen::Pitch {
            self.rect(18, 85, 684, 288, 0x004000);
            for (x, y, ex, ey) in [
                (18, 85, 702, 85),
                (18, 373, 702, 373),
                (18, 85, 18, 373),
                (702, 85, 702, 373),
                (360, 85, 360, 373),
                (18, 160, 126, 160),
                (126, 160, 126, 298),
                (126, 298, 18, 298),
                (702, 160, 594, 160),
                (594, 160, 594, 298),
                (594, 298, 702, 298),
            ] {
                self.line(x, y, ex, ey, TEXT);
            }
            if let Some(p) = c.match_view() {
                // [designed] Proportional accepted adapter projection: x=500+guest.y*12, y=300+guest.x*29 on1000x600.
                let point = |x: i16, y: i16| {
                    (
                        (360 + (y as i32) * 684 * 12 / 1000).clamp(18, 702),
                        (229 + (x as i32) * 288 * 29 / 600).clamp(85, 373),
                    )
                };
                for (player, marker) in p.view().players.iter().zip(p.markers()) {
                    let (x, y) = point(player.position.x, player.position.y);
                    self.pitch_glyph(
                        x - 4,
                        y - 8,
                        crate::timeline::numbered_marker(marker[0]),
                        Self::marker_color(marker[1]),
                    );
                }
                let (x, y) = point(p.view().ball.x, p.view().ball.y);
                self.rect(x - 1, y - 1, 3, 3, 0xffffff);
            }
            self.text(
                1,
                24,
                &format!(
                    "Players: numbers   Space: commentary   Esc/Enter: bench   Left/Right: speed {}",
                    c.speed
                ),
                TEXT,
                GROUND,
                78,
            );
        } else if let Some(board) = &c.quick {
            self.quick_board(board);
        } else if c.screen == Screen::History {
            for (i, line) in c.visible_history().iter().enumerate() {
                self.text(1, 5 + i, line, TEXT, GROUND, 78);
            }
            self.text(
                1,
                23,
                "Up/Down: line   PgUp/PgDn: page   Home/End: first/latest",
                TEXT,
                GROUND,
                78,
            );
            self.text(1, 24, "Space or Esc-return to pitch", TEXT, GROUND, 78);
        } else {
            self.text(
                25,
                7,
                if c.screen == Screen::HalfTime || c.is_resuming() {
                    "HALF TIME"
                } else {
                    "FULL TIME"
                },
                CYAN,
                GROUND,
                30,
            );
            self.text(
                4,
                10,
                if c.screen == Screen::HalfTime || c.is_resuming() {
                    if c.is_resuming() {
                        "Preparing second half..."
                    } else {
                        "Match paused. Press any key to review the bench."
                    }
                } else if c.exhibition {
                    "Exhibition complete."
                } else {
                    "Match complete. Press a key to record the result."
                },
                TEXT,
                GROUND,
                72,
            );
            self.text(
                4,
                12,
                if c.is_resuming() {
                    "Esc-cancel this match; campaign is unchanged."
                } else {
                    "Detailed match statistics are not available yet."
                },
                TEXT,
                GROUND,
                72,
            );
            self.text(
                20,
                24,
                if c.is_resuming() {
                    "Please wait"
                } else {
                    "press any key"
                },
                TEXT,
                GROUND,
                40,
            );
        }
    }
    /// [confirmed:T49 W031] The configuration panel: the original's six
    /// switches; only Watch match changes in this build.
    fn configuration_panel(&mut self, c: &Controller) {
        let items = [
            "Watch match",
            "Sacking",
            "Auto save game",
            "Friendlies",
            "Auto player select",
            "Continue",
        ];
        let x = 55;
        for (i, label) in items.iter().enumerate() {
            let selected = i == c.configuration_menu;
            let (fg, bg) = if selected {
                (GROUND, TEXT)
            } else {
                (TEXT, GROUND)
            };
            self.text(x, 5 + 2 * i, &format!("{label:<18}"), fg, bg, 18);
            let value = if i == 0 && !c.watch_match { "N" } else { "Y" };
            self.text(x + 18, 5 + 2 * i, value, fg, bg, 1);
        }
        self.text(55, 18, "Up/Down-move  Enter-select", TEXT, GROUND, 24);
    }
    /// [confirmed:T49/T102] The quick-result board: scoreboard, commentary and
    /// the scorer lists with minutes.
    fn quick_board(&mut self, board: &crate::quick::Board) {
        self.text(1, 1, "ONE", CYAN, GROUND, 10);
        self.text(40, 1, board.stage, CYAN, GROUND, 12);
        let names = [
            board.club_names[0].to_uppercase(),
            board.club_names[1].to_uppercase(),
        ];
        self.text(
            1,
            4,
            &format!("{:<16}{:>2}", names[0], board.score[0]),
            TEXT,
            GROUND,
            20,
        );
        self.text(1, 5, "versus", TEXT, GROUND, 8);
        self.text(
            1,
            6,
            &format!("{:<16}{:>2}", names[1], board.score[1]),
            TEXT,
            GROUND,
            20,
        );
        self.text(1, 8, &board.attendance.to_string(), TEXT, GROUND, 10);
        self.text(40, 4, "commentary", CYAN, GROUND, 30);
        for (i, line) in board.lines.iter().rev().take(3).rev().enumerate() {
            self.text(40, 6 + i, line, TEXT, GROUND, 37);
        }
        self.text(2, 12, "Scorers", CYAN, GROUND, 10);
        self.text(46, 12, "Scorers", CYAN, GROUND, 10);
        let mut rows = [13usize, 13usize];
        for scorer in &board.scorers {
            let side = usize::from(scorer.side).min(1);
            self.text(
                if side == 0 { 2 } else { 46 },
                rows[side],
                &format!("{:<16}{:>3}", scorer.name, scorer.minute),
                TEXT,
                GROUND,
                20,
            );
            rows[side] += 1;
        }
        self.text(
            20,
            24,
            if board.stage == "HALF TIME" {
                "press any key to play the second half"
            } else {
                "press a key to record the result"
            },
            TEXT,
            GROUND,
            50,
        );
    }
    /// [confirmed:T102/T104] The played round-28 table in the captured order.
    fn played_table(&mut self, played: &crate::played_league::PlayedLeague) {
        self.rect(0, 0, WIDTH as i32, HEIGHT as i32, 0x000080);
        self.text(
            0,
            1,
            &format!("{:^80}", "PREMIER LEAGUE"),
            0xffff55,
            0x000080,
            80,
        );
        let header = format!(
            "{:>2} {:<17} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2} {:>3} {:>3} {:>3}",
            "#", "TEAM", "P", "HW", "HD", "HL", "AW", "AD", "AL", "F", "A", "PTS"
        );
        self.text(0, 3, &header, CYAN, 0x000080, 80);
        for (index, row) in played.rows.iter().enumerate() {
            let data = &row.row;
            let line = format!(
                "{:>2} {:<17} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2} {:>3} {:>3} {:>3}",
                row.position,
                row.club,
                data.played,
                data.home[0],
                data.home[1],
                data.home[2],
                data.away[0],
                data.away[1],
                data.away[2],
                data.goals_for,
                data.goals_against,
                data.points
            );
            self.text(0, 4 + index, &line, TEXT, 0x000080, 80);
        }
        self.text(
            0,
            21,
            "Up/Down: division   Escape: management menu",
            TEXT,
            0x000080,
            80,
        );
    }
    /// [confirmed:T102/T103] The played round's eight results.
    fn played_results(&mut self, c: &Controller) {
        self.rect(0, 0, WIDTH as i32, HEIGHT as i32, 0x000080);
        self.text(
            0,
            1,
            &format!("{:^80}", "LEAGUE RESULTS"),
            0xffff55,
            0x000080,
            80,
        );
        // [T122] The watched 2-1 result shows the T121 model projection.
        if let Some(played) = crate::played_league::for_campaign(&c.editor.campaign) {
            for (index, score) in played.results.iter().enumerate() {
                self.text(
                    8,
                    4 + 2 * index,
                    &format!(
                        "{:<17} {:>1}v{:<1} {:<17}",
                        score.home, score.home_goals, score.away_goals, score.away
                    ),
                    TEXT,
                    0x000080,
                    60,
                );
            }
        }
        self.text(0, 23, "Any key: management menu", TEXT, 0x000080, 80);
    }
    /// [confirmed:T50, designed:T128] The witnessed market: the twenty listed
    /// names, Gould's recorded details and terms, and the two witnessed bid
    /// outcomes. Nothing beyond the records is drawn.
    fn market_screen(&mut self, m: &crate::market::Market) {
        let viewport = m.viewport();
        let ink = TEXT;
        let panel = 0x000080;
        self.rect(0, 0, 80, 25, GROUND);
        let title = format!("TRANSFERS   {}", m.tab_name());
        self.text(0, 0, &title, CYAN, panel, 34);
        match m.stage {
            crate::market::Stage::List | crate::market::Stage::Accepted => {
                let rows = m.rows();
                // the window trails the cursor's bottom edge as the capture's
                // own viewport did (T132)
                let start = m.window_start();
                for (i, row) in rows.iter().enumerate().skip(start).take(20) {
                    let fg = if i == m.index { panel } else { ink };
                    let bg = if i == m.index { CYAN } else { GROUND };
                    self.text(58, 2 + i - start, &format!("{:<13}", row.name), fg, bg, 13);
                    self.text(71, 2 + i - start, &row.letter, fg, bg, 1);
                }
                self.text(
                    0,
                    23,
                    "Up/Down: move   Enter: details   Esc: exit",
                    ink,
                    GROUND,
                    47,
                );
                if m.stage == crate::market::Stage::Accepted {
                    self.text(2, 21, "CONTRACT ACCEPTED : hit any key", CYAN, GROUND, 34);
                }
            }
            crate::market::Stage::Offer => {
                let d = &viewport.details;
                self.text(
                    0,
                    1,
                    &format!("{:<16} Age {}", d.name, d.age),
                    ink,
                    panel,
                    30,
                );
                self.text(0, 2, &format!("Pos. {:<18}", d.position), ink, panel, 34);
                self.text(
                    0,
                    3,
                    &format!("Country {:<15} Height {}", d.country, d.height),
                    ink,
                    panel,
                    44,
                );
                self.text(
                    0,
                    5,
                    &format!("Contract status {:<22}", d.contract_status),
                    ink,
                    panel,
                    40,
                );
                self.text(
                    0,
                    6,
                    &format!(
                        "Games remaining {:<14} Value {:>9}",
                        d.games_remaining, d.value
                    ),
                    ink,
                    panel,
                    46,
                );
                self.text(
                    0,
                    8,
                    &format!(
                        "Club total: {} games, {} goals, avg {}",
                        d.club_games, d.club_goals, d.club_average
                    ),
                    ink,
                    panel,
                    56,
                );
                self.text(0, 10, &format!("Wage {}", d.wage), ink, panel, 20);
                self.text(0, 12, &format!("RATING {}", d.rating), ink, panel, 24);
                self.text(50, 1, "MAKE YOUR", CYAN, panel, 12);
                self.text(52, 2, "OFFER", CYAN, panel, 12);
                self.text(52, 4, &format!("{:>9}", m.offer), ink, panel, 12);
                self.text(50, 8, "Up/Down-change   (1000)", ink, GROUND, 30);
                self.text(50, 9, "PgUp,PgDn-change  (10000)", ink, GROUND, 30);
                self.text(50, 10, "Home,End-change (100000)", ink, GROUND, 30);
                self.text(50, 12, "Enter-make offer", ink, GROUND, 20);
                self.text(50, 13, "Esc-give up", ink, GROUND, 14);
            }
            crate::market::Stage::Contract => {
                self.text(50, 1, "PLAYER CONTRACT", CYAN, panel, 17);
                self.text(50, 3, &viewport.details.name, ink, panel, 12);
                let values = [
                    format!("Length {}", m.length),
                    format!("Wage {}", m.wage),
                    format!(
                        "Allow internationals {}",
                        if m.internationals { "yes" } else { "no" }
                    ),
                    format!("Signing on fee {}", m.signing_on_fee),
                    "OFFER CONTRACT".to_string(),
                ];
                for (i, value) in values.iter().enumerate() {
                    let fg = if i == m.category { CYAN } else { ink };
                    self.text(50, 5 + i * 2, value, fg, panel, 26);
                }
                self.text(45, 17, "Enter-next category   Esc-cancel", ink, GROUND, 40);
            }
        }
        if !m.message.is_empty() {
            self.text(1, 24, &m.message, CYAN, GROUND, 78);
        }
    }
    /// [confirmed:T52, designed:T130] The staff browser: the recorded page of
    /// names, the recorded candidate's panel and the recorded answers.
    /// [confirmed:T139 F132] The Other-teams browser: the division list and
    /// the sixteen-club list on the left (the wrap witnessed at Down 16), the
    /// selected club's information panel in the middle, its squad on the
    /// right; the Insert's club view (witnessed for Manchester City) replaces
    /// the middle panel.
    fn other_teams_screen(&mut self, b: &crate::other_teams::Browser) {
        let panel = 0x000080;
        let ink = TEXT;
        self.rect(0, 0, 80, 25, GROUND);
        // the left panel: the division and the current page's clubs
        // (EUROPEAN's viewport; the other divisions their whole list)
        self.text(0, 1, &b.division_name(), ink, panel, 16);
        let (visible, offset) = b.visible();
        let cursor = b.cursor();
        for (i, club) in visible.iter().enumerate() {
            let absolute = offset + i;
            let fg = if absolute == cursor { panel } else { ink };
            let bg = if absolute == cursor { CYAN } else { GROUND };
            self.text(1, 2 + i, &format!("{:<15}", club.name), fg, bg, 15);
        }
        let footer = format!(
            "{}↑↓-move  ←→-division  INS-Change information  SPACEBAR-Squad  Esc-exit",
            if b.message.is_empty() {
                String::new()
            } else {
                format!("{}  ", b.message)
            }
        );
        self.text(0, 23, &footer, CYAN, GROUND, 80);
        let Some(club) = b.selected() else {
            return;
        };
        if b.view == crate::other_teams::View::Club {
            if b.skills {
                // [confirmed:T53 step-0031; F150] the witnessed skills
                // screen: M Bosnich's 22 bars, the manual's categories in
                // the recorded order; the bars render as the established
                // blocks ([designed] glyph - the faithful fact is the
                // values' proportionality).
                if let Ok(skills) = crate::other_teams::CitySkills::pinned() {
                    self.text(1, 0, "PLAYER SKILLS", CYAN, GROUND, 16);
                    for (i, category) in skills.categories.iter().enumerate() {
                        let y = 1 + i;
                        self.text(1, y, &category.category, ink, GROUND, 17);
                        let blocks = "■".repeat(category.value as usize);
                        self.text(20, y, &blocks, ink, GROUND, 20);
                    }
                }
                // the right panel: the club's full squad (the browser's
                // rendering, witnessed for City's recorded squad)
                self.text(52, 0, "FIRST TEAM", CYAN, GROUND, 12);
                for (i, player) in club.first.iter().enumerate() {
                    self.text(
                        52,
                        1 + i,
                        &format!("{:<13}{}", player.name, player.letter),
                        ink,
                        GROUND,
                        15,
                    );
                }
                let subs_at = 2 + club.first.len();
                self.text(52, subs_at, "SUBS", CYAN, GROUND, 12);
                for (i, player) in club.subs.iter().enumerate() {
                    self.text(
                        52,
                        subs_at + 1 + i,
                        &format!("{:<13}{}", player.name, player.letter),
                        ink,
                        GROUND,
                        15,
                    );
                }
                self.text(0, 23, "Esc-exit", CYAN, GROUND, 80);
                return;
            }
            // the Insert's club view: the recorded fields (witnessed for
            // Manchester City)            self.text(18, 1, &format!("{:<30}", club.name), ink, panel, 30);
            if let Ok(view) = b.club_view() {
                let rows = [
                    ("Name", "Name"),
                    ("Strips", "Strips"),
                    ("Country", "Country"),
                    ("League", "League"),
                    ("League position", "League position"),
                    ("Stadium capacity", "Stadium capacity"),
                    ("Support", "Support"),
                ];
                for (i, (_, field)) in rows.iter().enumerate() {
                    let y = 3 + i * 2;
                    self.text(19, y, *field, ink, panel, 22);
                    if let Some(value) = view.get(*field) {
                        self.text(43, y, value, ink, panel, 15);
                    }
                }
            }
            return;
        }
        // the browser view: the club's information panel in the middle
        self.text(18, 0, &format!("{:^32}", club.name), ink, panel, 32);
        let averages = ["formation", "confidence", "fitness", "energy", "hardness"];
        for (i, field) in averages.iter().enumerate() {
            let y = 2 + i * 2;
            self.text(19, y, field, ink, panel, 22);
            if let Some(value) = club.info.get(*field) {
                self.text(43, y, value, ink, panel, 15);
            }
        }
        self.text(19, 12, "RATINGS", CYAN, GROUND, 22);
        let lines = ["goalkeeper", "defence", "midfield", "attack"];
        for (i, line) in lines.iter().enumerate() {
            let y = 13 + i;
            self.text(19, y, line, ink, panel, 15);
            let blocks = "■".repeat(club.rating(line));
            self.text(35, y, &blocks, ink, panel, 17);
        }
        if let Some(value) = club.info.get("team_value") {
            self.text(19, 17, "TEAM VALUE", CYAN, GROUND, 22);
            self.text(43, 17, value, ink, panel, 15);
        }
        self.text(19, 18, "TACTICS", CYAN, GROUND, 22);
        let tactics = [
            "positioning",
            "possession",
            "passing",
            "aggression",
            "protection",
            "offside",
            "marking",
        ];
        for (i, field) in tactics.iter().enumerate() {
            let y = 19 + i;
            self.text(19, y, field, ink, panel, 22);
            if let Some(value) = club.tactics.get(*field) {
                self.text(43, y, value, ink, panel, 15);
            }
        }
        // the right panel: the club's full squad
        self.text(52, 0, "FIRST TEAM", CYAN, GROUND, 12);
        for (i, player) in club.first.iter().enumerate() {
            self.text(
                52,
                1 + i,
                &format!("{:<13}{}", player.name, player.letter),
                ink,
                GROUND,
                15,
            );
        }
        let subs_at = 2 + club.first.len();
        self.text(52, subs_at, "SUBS", CYAN, GROUND, 12);
        for (i, player) in club.subs.iter().enumerate() {
            self.text(
                52,
                subs_at + 1 + i,
                &format!("{:<13}{}", player.name, player.letter),
                ink,
                GROUND,
                15,
            );
        }
    }

    /// [confirmed:T54 W043/W056] The statistics screen: the locked
    /// prerequisite message, or the populated three panels (the top scorers,
    /// the team league statistics, the current form) with the division
    /// switching.
    fn statistics_screen(&mut self, s: &crate::statistics::Statistics, locked: bool) {
        self.rect(0, 0, 80, 25, GROUND);
        if locked {
            self.text(
                8,
                10,
                crate::statistics::PREREQUISITE,
                CYAN,
                GROUND,
                crate::statistics::PREREQUISITE.len(),
            );
            return;
        }
        let panels = s.panels();
        self.text(1, 0, "Top scorers (league and cups)", CYAN, GROUND, 30);
        self.text(40, 0, s.division_name(), CYAN, GROUND, 20);
        if let Some(panels) = panels {
            for (i, scorer) in panels.top_scorers.iter().enumerate() {
                self.text(
                    1,
                    1 + i,
                    &format!(
                        "{} {:<14} {:<18} {:>3}",
                        scorer.role_glyph, scorer.name, scorer.team, scorer.goals
                    ),
                    TEXT,
                    GROUND,
                    38,
                );
            }
            let mut y: usize = 1;
            for row in &panels.team_stats {
                self.text(40, y, &row.stat, TEXT, GROUND, 20);
                self.text(60, y, &row.club, TEXT, GROUND, 16);
                self.text(78, y, &row.count.to_string(), TEXT, GROUND, 2);
                y += 1;
            }
            self.text(40, y, "Current form", CYAN, GROUND, 20);
            y += 1;
            for row in &panels.form {
                self.text(40, y, &row.stat, TEXT, GROUND, 20);
                self.text(60, y, &row.club, TEXT, GROUND, 16);
                self.text(78, y, &row.count.to_string(), TEXT, GROUND, 2);
                y += 1;
            }
        }
        self.text(
            0,
            23,
            "↓,Enter-next division  Del,↑-previous division  Esc-exit",
            CYAN,
            GROUND,
            60,
        );
    }

    fn staff_screen(&mut self, b: &crate::staff::Browser) {
        let panel = 0x000080;
        let ink = TEXT;
        self.rect(0, 0, 80, 25, GROUND);
        let title = format!("Currently viewing :  {}", b.role_name());
        self.text(0, 1, &title, CYAN, GROUND, 40);
        let names = b.names();
        // the window trails the cursor's bottom edge as the capture's own
        // page did (T132)
        let start = b.window_start();
        for (i, name) in names.iter().enumerate().skip(start).take(20) {
            let fg = if i == b.row { panel } else { ink };
            let bg = if i == b.row { CYAN } else { GROUND };
            self.text(1, 2 + i - start, &format!("{:<14}", name), fg, bg, 14);
        }
        if let Some((candidate, current, previous)) = b.panel() {
            self.text(20, 2, "Name", ink, panel, 22);
            self.text(43, 2, &format!("{:>14}", candidate.name), ink, panel, 15);
            self.text(20, 4, "Country", ink, panel, 22);
            self.text(43, 4, &format!("{:>14}", candidate.country), ink, panel, 15);
            self.text(20, 6, "Rating", ink, panel, 22);
            self.text(43, 6, &format!("{:>14}", candidate.rating), ink, panel, 15);
            self.text(20, 8, "Current team", ink, panel, 22);
            self.text(43, 8, &format!("{:>14}", current), ink, panel, 15);
            self.text(20, 10, "Previous team", ink, panel, 22);
            self.text(43, 10, &format!("{:>14}", previous), ink, panel, 15);
            self.text(20, 12, "Cost per game", ink, panel, 22);
            self.text(
                43,
                12,
                &format!("{:>14}", candidate.cost_per_game),
                ink,
                panel,
                15,
            );
            self.text(20, 14, "Signing-on bonus", ink, panel, 22);
            self.text(
                43,
                14,
                &format!("{:>14}", candidate.signing_on_fee),
                ink,
                panel,
                15,
            );
        }
        let footer = b.footer();
        self.text(20, 22, &footer, ink, GROUND, 60);
        if !b.message.is_empty() {
            self.text(1, 24, &b.message, CYAN, GROUND, 78);
        }
    }

    /// [confirmed:T53 W043/W044/W045] The recorded history chapter's screens:
    /// the empty transfer-history page and the three recorded team panels,
    /// each drawn line for line as the capture shows it.
    fn team_history_screen(&mut self, b: &crate::team_history::Browser) {
        self.rect(0, 0, 80, 25, GROUND);
        for (row, line) in b.page().iter().enumerate() {
            self.text(0, row, line, TEXT, GROUND, line.chars().count().max(1));
        }
    }

    /// [confirmed:archaeology F41/F159] A loaded world's table renders R29
    /// rows in the saved R33 order; loading never re-sorts it.
    fn world_table(&mut self, world: &onenil_campaign::world::World, division: usize) {
        self.rect(0, 0, WIDTH as i32, HEIGHT as i32, 0x000080);
        let number = division as u8 + 1;
        let title = format!("{:^80}", world.league.division_name(number));
        self.text(0, 1, &title, 0xffff55, 0x000080, 80);
        self.text(
            0,
            3,
            " # TEAM                P HW HD HL AW AD AL   F   A PTS",
            CYAN,
            0x000080,
            80,
        );
        let start = division * 16;
        for (index, &club) in world.table_order()[start..start + 16].iter().enumerate() {
            let row = world.league_row(club);
            let line = format!(
                "{:>2} {:<17} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2} {:>3} {:>3} {:>3}",
                index + 1,
                world.club_name(club),
                row.played,
                row.home[0],
                row.home[1],
                row.home[2],
                row.away[0],
                row.away[1],
                row.away[2],
                row.goals_for,
                row.goals_against,
                row.points,
            );
            self.text(0, 4 + index, &line, TEXT, 0x000080, 80);
        }
        self.text(
            0,
            24,
            "Down-next  Up-previous  Esc-exit",
            CYAN,
            0x000080,
            80,
        );
    }

    /// [designed:T200] The main menu of a loaded game, as the original draws it; a message, when there is one, goes over the
    /// bottom row.
    fn original_main(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::Main {
            return false;
        }
        let (Some(world), Some(exe)) = (c.editor.campaign.world(), c.original.as_ref()) else {
            return false;
        };
        // the original's menu row: 1 is PLAY NEXT GAME, 2 the second manager's, 3 Players
        let row = if c.menu == 0 { 1 } else { c.menu + 2 };
        let Some(page) =
            crate::original_screen::main_menu(&exe.exe, world, &c.game_name, row, c.club_view)
        else {
            return false;
        };
        self.page(&page, &exe.colours);
        if !c.message.is_empty() {
            self.text(0, 24, &c.message, exe.colours[14], exe.colours[0], 80);
        }
        true
    }
    /// [designed:T260] The configuration box over the main menu, its own row marked there.
    fn original_configuration(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::Configuration {
            return false;
        }
        let (Some(world), Some(exe)) = (c.editor.campaign.world(), c.original.as_ref()) else {
            return false;
        };
        let Some(mut page) =
            crate::original_screen::main_menu(&exe.exe, world, &c.game_name, 17, c.club_view)
        else {
            return false;
        };
        let row = c.configuration_menu + 1;
        if crate::original_screen::configuration(&mut page, &exe.exe, world, row).is_none() {
            return false;
        }
        self.page(&page, &exe.colours);
        if !c.message.is_empty() {
            self.text(0, 24, &c.message, exe.colours[14], exe.colours[0], 80);
        }
        true
    }
    fn page(&mut self, page: &crate::original_screen::Page, colours: &[u32; 16]) {
        for (i, &(code, attribute)) in page.0.iter().enumerate() {
            self.cell(
                i % crate::original_screen::COLUMNS,
                i / crate::original_screen::COLUMNS,
                crate::original_screen::character(code),
                colours[usize::from(attribute & 15)],
                colours[usize::from((attribute >> 4) & 7)],
            );
        }
    }
    /// [designed:T250] A watched match, as the original draws it.
    fn original_watched(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::Watched {
            return false;
        }
        let (Some(shown), Some(exe)) = (c.watched.as_ref(), c.original.as_ref()) else {
            return false;
        };
        // the board's number is `30 - n`: the window's speed takes `n`'s place
        let Some(page) = shown.page(&exe.exe, 30u8.saturating_sub(c.speed)) else {
            return false;
        };
        self.page(&page, &exe.colours);
        true
    }
    /// [designed:T200] The week's transfer news, as the original draws it.
    fn original_news(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::WeekNews {
            return false;
        }
        let (Some(world), Some(exe)) = (c.editor.campaign.world(), c.original.as_ref()) else {
            return false;
        };
        let Some(page) = crate::original_screen::transfer_news(&exe.exe, world, &c.news) else {
            return false;
        };
        self.page(&page, &exe.colours);
        true
    }
    /// [designed:T201] A cup week's screen, over the game as the week handler saw it.
    fn original_draw(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::CupDraw {
            return false;
        }
        let world = match c.draws.first() {
            Some(crate::cups::Drawn::Drawn { .. }) => c.drawn_after.as_ref(),
            _ => c.drawn_world.as_ref(),
        };
        let (Some(world), Some(&shown), Some(exe)) = (world, c.draws.first(), c.original.as_ref())
        else {
            return false;
        };
        let Some(page) = crate::cups::draw_screen(&exe.exe, world, shown) else {
            return false;
        };
        self.page(&page, &exe.colours);
        true
    }
    /// [designed:T201] The cup results, as the original draws them.
    fn original_cups(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::CupResults {
            return false;
        }
        let (Some(world), Some(exe)) = (c.editor.campaign.world(), c.original.as_ref()) else {
            return false;
        };
        let Some(page) = crate::cups::page(&exe.exe, world, c.cup_page) else {
            return false;
        };
        self.page(&page, &exe.colours);
        true
    }
    /// [designed:T200] The statement, as the original draws it.
    fn original_statement(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::WeekStatement {
            return false;
        }
        let (Some(shown), Some(exe)) = (c.cashflow.as_ref(), c.original.as_ref()) else {
            return false;
        };
        // the numbers stay as they stood when the screen was opened
        let world = &shown.before;
        let Some(mut page) = crate::original_screen::statement(&exe.exe, world) else {
            return false;
        };
        if let Some(row) = shown.row {
            let initial = world
                .save_bytes()
                .get(
                    onenil_campaign::guest::Region::Initials.offset()
                        + usize::from(world.manager_name_id()),
                )
                .copied()
                .unwrap_or(b' ');
            let name: Vec<u8> = world.manager_name().chars().map(|c| c as u8).collect();
            if crate::cashflow::draw(&mut page, &exe.exe, row, (initial, &name)).is_none() {
                return false;
            }
        }
        self.page(&page, &exe.colours);
        true
    }
    /// [designed:T200] The statistics, as the original draws them; a locked screen is its row 25 over the menu.
    fn original_statistics(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::Statistics {
            return false;
        }
        let (Some(world), Some(exe)) = (c.editor.campaign.world(), c.original.as_ref()) else {
            return false;
        };
        let page = if c.statistics_locked {
            let row = c.menu + 2;
            crate::original_screen::main_menu(&exe.exe, world, &c.game_name, row, c.club_view)
                .zip(crate::statistics::notice(&exe.exe))
                .map(|(mut page, notice)| {
                    crate::original_screen::message_over(&mut page, &notice);
                    page
                })
        } else {
            crate::statistics::page(&exe.exe, world, c.statistics_division)
        };
        let Some(page) = page else {
            return false;
        };
        self.page(&page, &exe.colours);
        true
    }
    /// [designed:T200] The player history list and the team histories, as the original draws them.
    fn original_histories(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::TeamHistory {
            return false;
        }
        let (Some(screens), Some(world), Some(exe)) = (
            c.histories.as_ref(),
            c.editor.campaign.world(),
            c.original.as_ref(),
        ) else {
            return false;
        };
        let Some(page) = screens.page(&exe.exe, world) else {
            return false;
        };
        self.page(&page, &exe.colours);
        if !c.message.is_empty() {
            self.text(0, 24, &c.message, exe.colours[14], exe.colours[0], 80);
        }
        true
    }
    /// [designed:T200] The league table, as the original draws it.
    fn original_table(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::LeagueTables {
            return false;
        }
        let (Some(world), Some(exe)) = (c.editor.campaign.world(), c.original.as_ref()) else {
            return false;
        };
        let page = c.league_division as u8 + 1;
        let Some(page) = crate::original_screen::league_table(&exe.exe, world, page) else {
            return false;
        };
        self.page(&page, &exe.colours);
        true
    }
    /// [designed:T200] The league results, as the original draws them.
    fn original_results(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::WeekResults {
            return false;
        }
        let (Some(world), Some(exe)) = (c.editor.campaign.world(), c.original.as_ref()) else {
            return false;
        };
        let Some(page) =
            crate::original_screen::league_results(&exe.exe, world, world.week(), c.results_league)
        else {
            return false;
        };
        self.page(&page, &exe.colours);
        true
    }
    /// [designed:T200] The weekly fixtures, as the original draws them.
    fn original_fixtures(&mut self, c: &Controller) -> bool {
        if c.screen != Screen::WeekFixtures {
            return false;
        }
        let (Some(world), Some(exe)) = (c.editor.campaign.world(), c.original.as_ref()) else {
            return false;
        };
        let (cursor, top) = c.fixtures_at;
        let week = world.week().wrapping_add(1);
        let Some(page) = crate::original_screen::fixtures(&exe.exe, world, week, top, cursor)
        else {
            return false;
        };
        self.page(&page, &exe.colours);
        if !c.message.is_empty() {
            self.text(0, 24, &c.message, exe.colours[14], exe.colours[0], 80);
        }
        true
    }
    pub fn draw(&mut self, c: &Controller) {
        // [designed:T202] the squad screen is a page of its own (`squad_screen.rs`)
        if c.screen == Screen::Squad {
            let colours = c.original.as_ref().map(|o| o.colours);
            if let (Some(page), Some(colours)) =
                (c.squad_screen.as_ref().and_then(|s| s.page()), colours)
            {
                self.page(&page, &colours);
                return;
            }
        }
        if c.screen == Screen::Market {
            let colours = c.original.as_ref().map(|o| o.colours);
            if let (Some(page), Some(colours)) =
                (c.market_screen.as_ref().and_then(|m| m.page()), colours)
            {
                self.page(&page, &colours);
                return;
            }
        }
        if c.screen == Screen::Hiring {
            let colours = c.original.as_ref().map(|o| o.colours);
            if let (Some(page), Some(colours)) =
                (c.staff_screen.as_ref().and_then(|s| s.page()), colours)
            {
                self.page(&page, &colours);
                return;
            }
        }
        if c.screen == Screen::Teams {
            let colours = c.original.as_ref().map(|o| o.colours);
            if let (Some(page), Some(colours)) =
                (c.teams_screen.as_ref().and_then(|t| t.page()), colours)
            {
                self.page(&page, &colours);
                return;
            }
        }
        // [designed:T209] the new game's screens are pages of their own (`new_game.rs`)
        if c.screen == Screen::NewGame {
            let colours = c.original.as_ref().map(|o| o.colours);
            if let (Some(page), Some(colours)) =
                (c.new_game.as_ref().and_then(|g| g.page()), colours)
            {
                self.page(&page, &colours);
                return;
            }
        }
        // [designed:T203] the season's screens are pages of their own (`history.rs`)
        if c.screen == Screen::Season {
            match c.season_page() {
                Some((page, colours)) => self.page(&page, &colours),
                None => self.text(
                    0,
                    24,
                    "Your 1-0.EXE and 1-0.PAL are needed here.",
                    0xFFFFFF,
                    0,
                    80,
                ),
            }
            if !c.message.is_empty() {
                self.text(0, 24, &c.message, 0xffff55, 0, 80);
            }
            return;
        }
        if self.original_watched(c)
            || self.original_fixtures(c)
            || self.original_table(c)
            || self.original_statistics(c)
            || self.original_histories(c)
            || self.original_statement(c)
            || self.original_cups(c)
            || self.original_draw(c)
            || self.original_news(c)
            || self.original_results(c)
            || self.original_main(c)
            || self.original_configuration(c)
        {
            return;
        }
        match c.screen {
            // drawn above from the player's own files
            Screen::CupResults => self.text(0, 24, "Cup results: Esc.", TEXT, GROUND, 80),
            Screen::CupDraw => self.text(0, 24, "Cup results: a key goes on.", TEXT, GROUND, 80),
            // [designed:T253] the original's own page, as the week wrote it
            Screen::TeamScreen => {
                if let (Some(cells), Some(original)) = (c.team.as_ref(), c.original.as_ref()) {
                    let page = crate::original_screen::Page(
                        cells.chunks(2).map(|c| (c[0], c[1])).collect(),
                    );
                    self.page(&page, &original.colours);
                }
            }
            // [designed:T202] the week's box as plain lines
            Screen::Asked => {
                self.rect(0, 0, 80, 25, GROUND);
                if let Some(dialog) = c.asked.as_ref() {
                    match (dialog.page(), c.original.as_ref()) {
                        (Some(page), Some(original)) => self.page(&page, &original.colours),
                        _ => {
                            for (row, line) in dialog.lines().iter().enumerate() {
                                self.text(4, 8 + row, line, TEXT, GROUND, 74);
                            }
                        }
                    }
                }
            }
            // drawn above from the player's own files
            Screen::Watched => {
                self.text(0, 24, "Watched match: Return to go on.", TEXT, GROUND, 80)
            }
            // drawn above from the player's own files
            Screen::WeekStatement => {
                self.text(0, 24, "Cash flow: any key leaves.", TEXT, GROUND, 80)
            }
            Screen::TransferMarket => self.market_screen(&c.market),
            Screen::Staff => self.staff_screen(&c.staff),
            Screen::OtherTeams => self.other_teams_screen(&c.other_teams),
            Screen::Statistics => self.statistics_screen(&c.statistics, c.statistics_locked),
            // drawn above
            Screen::Season
            | Screen::NewGame
            | Screen::Squad
            | Screen::Market
            | Screen::Hiring
            | Screen::Teams => {}
            // [confirmed:T53 W044/W045] The recorded history screens, drawn
            // verbatim from the pinned fixture.
            Screen::TeamHistory => self.team_history_screen(&c.team_history),
            // [confirmed: W033] The unplayed division table: the captured club
            // order and zero counters. No played row is invented here.
            Screen::LeagueTables => {
                if let Some(world) = c.editor.campaign.world() {
                    self.world_table(world, c.league_division);
                    return;
                }
                // [confirmed:T102/T103/T104] The played league shows the
                // captured round-28 rows; Division One keeps the unplayed T116
                // zeros.
                if c.league_division == 0 {
                    // [T122] The watched 2-1 result shows the T121 projection.
                    if let Some(played) = crate::played_league::for_campaign(&c.editor.campaign) {
                        self.played_table(&played);
                        return;
                    }
                }
                self.rect(0, 0, WIDTH as i32, HEIGHT as i32, 0x000080);
                let division = c.league_division.min(self.league.divisions.len() - 1);
                let name = self.league.divisions[division].name.clone();
                let clubs = self.league.divisions[division].clubs.clone();
                let title = format!("{name:^80}");
                self.text(0, 1, &title, 0xffff55, 0x000080, 80);
                let header = format!(
                    "{:>2} {:<17} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2} {:>3} {:>3} {:>3}",
                    "#", "TEAM", "P", "HW", "HD", "HL", "AW", "AD", "AL", "F", "A", "PTS"
                );
                self.text(0, 3, &header, CYAN, 0x000080, 80);
                for (index, club) in clubs.iter().enumerate() {
                    let row = format!(
                        "{:>2} {:<17} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2} {:>2} {:>3} {:>3} {:>3}",
                        index + 1,
                        club,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0
                    );
                    self.text(0, 4 + index, &row, TEXT, 0x000080, 80);
                }
                self.text(
                    0,
                    24,
                    "Down-next  Up-previous  Esc-exit",
                    CYAN,
                    0x000080,
                    80,
                );
            }
            // [confirmed: W001] The startup question. Text only: no original
            // title art or executable bytes are embedded.
            Screen::Startup => {
                self.rect(0, 0, WIDTH as i32, HEIGHT as i32, 0x000080);
                self.text(26, 9, "ONE-NIL '96", 0xffff55, 0x000080, 28);
                self.text(
                    13,
                    12,
                    "Do you want to load a saved game? (Y/N)",
                    TEXT,
                    0x000080,
                    54,
                );
                self.text(
                    0,
                    24,
                    "Y-load   N-new game (not implemented in this rebuild)",
                    CYAN,
                    0x000080,
                    60,
                );
            }
            Screen::SavedGames => {
                self.sheet("saved-games");
                self.rect(26 * 9, 14 * 16, 18 * 9, 9 * 16, 0x280082);
                let start = c.load_index.saturating_sub(8);
                for (row, name) in c.load_entries.iter().enumerate().skip(start).take(9) {
                    let selected = row == c.load_index;
                    self.text(
                        26,
                        14 + row - start,
                        name,
                        if selected { 0 } else { TEXT },
                        if selected { TEXT } else { 0x280082 },
                        18,
                    );
                }
                self.text(
                    0,
                    24,
                    "Native/original saves: Enter-load  F9-return  Esc-keeps list",
                    CYAN,
                    0,
                    80,
                );
            }
            Screen::Players | Screen::Options | Screen::Instructions => self.players(c),
            Screen::MatchSquad => self.match_squad(c),
            Screen::CashFlow => self.cash_flow(c),
            Screen::TransferNews => self.transfer_news(c),
            Screen::Preparing if c.is_resuming() => self.match_view(c),
            Screen::Pitch | Screen::History | Screen::HalfTime | Screen::FullTime => {
                self.match_view(c)
            }
            Screen::Preparation | Screen::Preparing => {
                if c.exhibition {
                    self.pixels.fill(GROUND);
                    self.text(2, 1, "SEPARATE EXHIBITION", CYAN, GROUND, 60);
                    self.text(2, 3, "Blackburn R v Sheffield Wed", TEXT, GROUND, 60);
                    self.text(2, 5, "Fixed reference64 lineup", TEXT, GROUND, 60);
                    self.text(2, 9, "PLAY GAME", GROUND, TEXT, 20);
                    self.text(
                        1,
                        24,
                        "Enter-prepare  Esc-return  Campaign squad is separate",
                        TEXT,
                        GROUND,
                        78,
                    );
                } else {
                    self.sheet("preparation");
                    self.text(0, 0, "MATCH PREPARATION", CYAN, GROUND, 20);
                    self.roster(c, 58);
                    self.team_panel(c);
                    self.text(2, 4, &c.editor.campaign.club.name, TEXT, GROUND, 16);
                    self.text(
                        2,
                        6,
                        &c.editor.campaign.next_fixture.opponent_name,
                        TEXT,
                        GROUND,
                        16,
                    );
                    // [designed:T70] Replace the actual menu labels, not the
                    // substitution counter. Static mockup values never select actions.
                    for (i, label) in [
                        c.editor.campaign.next_fixture.opponent_name.as_str(),
                        "Match stats",
                        "PLAY GAME",
                        "Change tactics",
                    ]
                    .iter()
                    .enumerate()
                    {
                        let selected = i == c.preparation_menu;
                        self.text(
                            2,
                            12 + i * 2,
                            label,
                            if selected { GROUND } else { TEXT },
                            if selected { TEXT } else { GROUND },
                            16,
                        );
                    }
                    self.text(
                        0,
                        24,
                        if c.preparation_menu == 2 {
                            "Enter: play match   Up/Down: select   Space: squad   Esc: back   E: exhibition"
                        } else {
                            "Up/Down: select PLAY GAME   Enter: choose   Space: squad   Esc: back"
                        },
                        TEXT,
                        GROUND,
                        80,
                    );
                }
                if c.screen == Screen::Preparing {
                    self.rect(90, 112, 540, 96, 0);
                    self.text(
                        12,
                        8,
                        if c.exhibition {
                            "Preparing exhibition..."
                        } else {
                            "Preparing campaign match..."
                        },
                        CYAN,
                        0,
                        56,
                    );
                    self.text(
                        12,
                        10,
                        "Esc-cancel; saved campaign is unchanged",
                        TEXT,
                        0,
                        56,
                    );
                }
            }
            Screen::Bench => {
                self.pixels.fill(GROUND);
                self.match_header(c);
                self.text(2, 7, "BENCH", CYAN, GROUND, 25);
                self.text(2, 10, "PLAY GAME", GROUND, TEXT, 20);
                if c.interval_halftime() {
                    // [designed:T78] The witnessed exchange is reachable from here.
                    self.text(
                        2,
                        13,
                        "Space: squad (witnessed Pearce/Gale exchange)",
                        TEXT,
                        GROUND,
                        76,
                    );
                } else {
                    self.text(
                        2,
                        13,
                        "Player changes are not available in this build yet.",
                        TEXT,
                        GROUND,
                        76,
                    );
                }
                self.text(2, 24, "Enter: PLAY GAME / continue match", TEXT, GROUND, 76);
            }
            Screen::LeagueResults => {
                self.played_results(&c);
            }
            // drawn by `original_news`, which a session with news always satisfies
            Screen::WeekNews => self.text(0, 24, "Transfer news: any key.", TEXT, GROUND, 80),
            Screen::WeekResults => self.text(0, 24, "League results: Esc.", TEXT, GROUND, 80),
            Screen::WeekFixtures => self.text(0, 24, "Weekly fixtures: Esc.", TEXT, GROUND, 80),
            Screen::Main | Screen::Configuration | Screen::Quit => {
                self.sheet("main");
                self.team_panel(c);
                self.text(70, 1, &c.game_name, TEXT, GROUND, 8);
                self.text(2, 2, &c.editor.campaign.club.name, TEXT, GROUND, 16);
                self.text(2, 4, &c.editor.campaign.manager.name, TEXT, GROUND, 16);
                let digits = c.editor.campaign.cash.to_string();
                let grouped = digits
                    .chars()
                    .rev()
                    .enumerate()
                    .flat_map(|(i, ch)| {
                        if i > 0 && i % 3 == 0 && ch != '-' {
                            vec![',', ch]
                        } else {
                            vec![ch]
                        }
                    })
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>();
                self.text(2, 6, &grouped, TEXT, GROUND, 16);
                self.text(
                    9,
                    8,
                    &format!(
                        "{}/{:02}",
                        c.editor.campaign.season.start_year,
                        c.editor.campaign.season.end_year % 100
                    ),
                    TEXT,
                    GROUND,
                    9,
                );
                self.text(
                    2,
                    12,
                    &c.editor.campaign.next_fixture.opponent_name,
                    TEXT,
                    GROUND,
                    16,
                );
                // [review #176 F2] After the authenticated week the panel shows
                // the following fixture consistently — the original's menu-after
                // stage shows Aragones, "Friendly #2" and away (runs/T81 session
                // r0007; records/T82 menu_markers) — where the static sheet still
                // carries the played opponent's manager, competition and venue.
                if let Some(world) = c.editor.campaign.world() {
                    // Do not leave the seeded PSG manager/competition/venue on
                    // an arbitrary loaded world. The manager's generic name
                    // decode is a later presentation slice; the other fields
                    // come from the world's own calendar and club records.
                    self.text(2, 14, "                ", TEXT, GROUND, 16);
                    let opponent = c.editor.campaign.next_fixture.opponent as u8;
                    if opponent != 0 {
                        self.text(
                            2,
                            16,
                            &world.league.division_name(world.division(opponent)),
                            TEXT,
                            GROUND,
                            16,
                        );
                        self.text(
                            2,
                            18,
                            &world.position(opponent).to_string(),
                            TEXT,
                            GROUND,
                            16,
                        );
                    } else {
                        self.text(2, 16, "                ", TEXT, GROUND, 16);
                        self.text(2, 18, "                ", TEXT, GROUND, 16);
                    }
                    self.text(
                        1,
                        20,
                        &format!("Kind {}", c.editor.campaign.next_fixture.competition_code),
                        TEXT,
                        GROUND,
                        17,
                    );
                    self.text(
                        13,
                        21,
                        if c.editor.campaign.next_fixture.venue_code == 0 {
                            "away"
                        } else {
                            "home"
                        },
                        TEXT,
                        GROUND,
                        4,
                    );
                } else if c.editor.campaign.week_index >= 1 {
                    let receipt = if c.editor.campaign.week_index == 2 {
                        crate::week::WeekReceipt::for_campaign(&c.editor.campaign)
                    } else {
                        crate::week::WeekReceipt::pinned()
                    };
                    self.text(2, 14, &receipt.following_fixture.manager, TEXT, GROUND, 16);
                    self.text(
                        1,
                        20,
                        &format!("Friendly #{}", c.editor.campaign.week_index + 1),
                        TEXT,
                        GROUND,
                        17,
                    );
                    let venue = if c.editor.campaign.next_fixture.venue_code == 0 {
                        "away"
                    } else {
                        "home"
                    };
                    self.text(13, 21, venue, TEXT, GROUND, 4);
                }
                self.text(
                    0,
                    24,
                    &c.recorded_result_text().unwrap_or_else(|| {
                        if c.menu == 0 {
                            "Enter: start match   Up/Down: select   Space: squad   F7: save"
                        } else {
                            "Enter: open selected item   Up/Down: select   Space: squad   F7: save"
                        }
                        .into()
                    }),
                    TEXT,
                    GROUND,
                    80,
                );
                let items = [
                    "PLAY NEXT GAME",
                    "Players",
                    "Next opponents",
                    "Transfer market",
                    "Use scout",
                    "New staff",
                    "League tables",
                    "League results",
                    "Cup results",
                    "Weekly fixtures",
                    "Fixture list",
                    "Statistics",
                    "Player/team history",
                    "Seasonal history",
                    "Other teams",
                    "Game configuration",
                    "Cashflow",
                ];
                for (i, s) in items.iter().enumerate() {
                    let row = if i == 0 { 4 } else { i + 5 };
                    self.text(
                        58,
                        row,
                        s,
                        if i == c.menu { GROUND } else { TEXT },
                        if i == c.menu { TEXT } else { GROUND },
                        20,
                    );
                }
                if c.screen == Screen::Configuration {
                    self.configuration_panel(c);
                }
                if c.screen == Screen::Quit {
                    self.rect(180, 144, 360, 80, 0);
                    self.text(22, 10, "Quit? Y / N", CYAN, 0, 36);
                }
            }
        }
        if !c.message.is_empty() {
            self.text(0, 24, &c.message, 0xffff55, 0, 80);
        }
    }
    /// [designed] Read-only diagnostic binds a state observation to its rendered RGB pixels.
    pub fn observed(&self, mut state: serde_json::Value) -> serde_json::Value {
        let rgb: Vec<u8> = self
            .pixels
            .iter()
            .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
            .collect();
        state["raster_sha256"] = format!("{:x}", Sha256::digest(rgb)).into();
        state
    }
    pub fn scaled(&self, width: usize, height: usize) -> Vec<u32> {
        let mut out = vec![0x111111; width * height];
        let scale = (width as f64 / WIDTH as f64).min(height as f64 / HEIGHT as f64);
        let w = (WIDTH as f64 * scale).floor() as usize;
        let h = (HEIGHT as f64 * scale).floor() as usize;
        let (ox, oy) = ((width - w) / 2, (height - h) / 2);
        for y in 0..h {
            for x in 0..w {
                out[(oy + y) * width + ox + x] =
                    self.pixels[(y * HEIGHT / h) * WIDTH + x * WIDTH / w];
            }
        }
        out
    }
}
fn wrapped(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if !line.is_empty() && line.len() + 1 + word.len() > width {
                lines.push(line);
                line = String::new();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines
}

#[cfg(test)]
mod campaign_labels_tests {
    use super::*;
    #[test]
    fn saved_instruction_labels_follow_original_bits() {
        let font = std::env::var_os("ONENIL_DESKTOP_FONT").expect("set verified replacement font");
        let renderer = Renderer::new(Path::new(&font)).unwrap();
        let mut c = Controller::default();
        let keeper = c.editor.player(2598).unwrap();
        assert_eq!(
            renderer.instruction_text(&c, keeper, 0),
            "come out of box P"
        );
        c.editor.campaign.set_instructions(2598, 16).unwrap();
        let keeper = c.editor.player(2598).unwrap();
        assert_eq!(renderer.instruction_text(&c, keeper, 0), "stay in box P");
        assert_eq!(renderer.labels.positions[1], "sweeper");
        let pearce = c.editor.player(2582).unwrap();
        assert_eq!(renderer.instruction_text(&c, pearce, 0), "stay back P");
        assert_eq!(renderer.instruction_text(&c, pearce, 2), "short passes");
    }
}

#[cfg(test)]
mod refusal_tests {
    use super::*;
    use crate::controller::Key;

    #[test]
    fn refused_campaign_renders_complete_recovery_instruction() {
        let font = std::env::var_os("ONENIL_DESKTOP_FONT").expect("set verified replacement font");
        let mut controller = Controller::default();
        controller
            .editor
            .campaign
            .exchange(
                onenil_campaign::Location::First(0),
                onenil_campaign::Location::First(1),
            )
            .unwrap();
        controller.key(Key::Enter);
        controller.key(Key::Enter);
        assert_eq!(controller.screen, Screen::Preparation);
        assert!(!controller.prepare_requested);
        let expected = crate::campaign_match::REFUSAL;
        assert!(expected.len() <= 80);
        let mut actual = Renderer::new(Path::new(&font)).unwrap();
        actual.draw(&controller);
        let mut reference = Renderer::new(Path::new(&font)).unwrap();
        reference.text(0, 24, expected, 0xffff55, 0, 80);
        assert_eq!(
            &actual.pixels[384 * WIDTH..],
            &reference.pixels[384 * WIDTH..]
        );
        // Recovery words have visible ink, including the final period.
        for cell in 45..expected.len() {
            if expected.as_bytes()[cell] != b' ' {
                assert!((384..400)
                    .any(|y| (cell * 9..cell * 9 + 9)
                        .any(|x| actual.pixels[y * WIDTH + x] == 0xffff55)));
            }
        }
    }
}

#[cfg(test)]
mod readability_tests {
    use super::*;
    use crate::controller::Key;
    fn renderer() -> Renderer {
        Renderer::new(Path::new(
            &std::env::var_os("ONENIL_DESKTOP_FONT").expect("verified font"),
        ))
        .unwrap()
    }
    fn region(r: &Renderer, x: usize, y: usize, w: usize, h: usize) -> Vec<u32> {
        (y..y + h)
            .flat_map(|yy| r.pixels[yy * WIDTH + x..yy * WIDTH + x + w].iter().copied())
            .collect()
    }
    #[test]
    fn readability_glyphs_keep_native_columns_and_stay_in_their_cell() {
        let mut r = renderer();
        for ch in ['M', 'W', 'm', '0', '1', 'g', 'Á'] {
            r.pixels.fill(0x123456);
            r.cell(4, 3, ch, 0xffffff, 0);
            let (m, bitmap) = r.font.rasterize(ch, 16.0);
            let ascent = r.font.horizontal_line_metrics(16.0).unwrap().ascent.round() as i32;
            let mut expected = vec![0; 9 * 16];
            for gy in 0..m.height {
                for gx in 0..m.width {
                    let x = gx as i32 + m.xmin;
                    let y = ascent - m.height as i32 - m.ymin + gy as i32;
                    if (0..9).contains(&x)
                        && (0..16).contains(&y)
                        && bitmap[gy * m.width + gx] >= 128
                    {
                        expected[y as usize * 9 + x as usize] = 0xffffff;
                    }
                }
            }
            assert_eq!(region(&r, 36, 48, 9, 16), expected, "native glyph {ch}");
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    if !(36..45).contains(&x) || !(48..64).contains(&y) {
                        assert_eq!(r.pixels[y * WIDTH + x], 0x123456, "glyph escapes {ch}");
                    }
                }
            }
            for (w, h) in [(1440, 900), (1280, 800)] {
                assert!(r
                    .scaled(w, h)
                    .iter()
                    .all(|p| [0, 0xffffff, 0x123456, 0x111111].contains(p)));
            }
        }
    }
    #[test]
    fn readability_preparation_has_one_play_action_and_aligned_roster() {
        let mut c = Controller::default();
        c.key(Key::Enter);
        let mut actual = renderer();
        actual.draw(&c);
        let mut template = renderer();
        template.sheet("preparation");
        assert_eq!(
            region(&actual, 9, 9 * 16, 17 * 9, 16),
            region(&template, 9, 9 * 16, 17 * 9, 16),
            "substitution count must not become a duplicate PLAY GAME"
        );
        template.text(2, 16, "PLAY GAME", GROUND, TEXT, 16);
        assert_eq!(
            region(&actual, 18, 16 * 16, 16 * 9, 16),
            region(&template, 18, 16 * 16, 16 * 9, 16),
            "highlight the real selected action"
        );
        let mut players = Controller::default();
        players.key(Key::Space);
        let mut player_raster = renderer();
        player_raster.draw(&players);
        assert_eq!(
            region(&actual, 57 * 9, 0, 18 * 9, 23 * 16),
            region(&player_raster, 57 * 9, 0, 18 * 9, 23 * 16),
            "one roster column layout on both screens"
        );
    }
    #[test]
    fn readability_start_hints_match_actual_enter_routes() {
        let mut c = Controller::default();
        let mut actual = renderer();
        let mut expected = renderer();
        for (screen, hint) in [
            (
                Screen::Main,
                "Enter: start match   Up/Down: select   Space: squad   F7: save",
            ),
            (
                Screen::Preparation,
                "Enter: play match   Up/Down: select   Space: squad   Esc: back   E: exhibition",
            ),
        ] {
            assert_eq!(c.screen, screen);
            actual.draw(&c);
            expected.text(0, 24, hint, TEXT, GROUND, 80);
            assert_eq!(
                region(&actual, 0, 384, WIDTH, 16),
                region(&expected, 0, 384, WIDTH, 16)
            );
            c.key(Key::Enter);
        }
        assert_eq!(c.screen, Screen::Preparing);
        assert!(c.prepare_requested);
    }
}

#[cfg(test)]
mod numbered_pitch_tests {
    use super::*;
    #[test]
    fn numbered_pitch_uses_original_digit_not_an_invented_figure() {
        // [designed] Synthetic raster probe, not a simulated match. Physical
        // scene1 deliberately carries selector2 to protect their distinction.
        let players: Vec<_>=(0..22).map(|i| serde_json::json!({
            "scene":i+1,"player":2581+i,"club":if i<11 {130} else {17},
            "focus":false,"position":if i==0 {serde_json::json!({"x":-4,"y":-15})} else {serde_json::json!({"x":7,"y":36})}
        })).collect();
        let view =
            serde_json::json!({"clock":0,"score":[0,0],"ball":{"x":7,"y":-36},"players":players});
        let row: Vec<_> = (0..22)
            .map(|i| [if i == 0 { 2 } else { i + 1 }, if i < 11 { 11 } else { 9 }])
            .collect();
        let timeline = serde_json::from_value(serde_json::json!({
            "club_names":["Blackburn R","P St Germain"],"initial":view,
            "frames":[{"view":view,"events":[]}],"setup_events":[],"native_return":"0AB9:EBE2",
            "draws":0,"clock_rows":0,"seed":0,"clubs":[130,17],"marker_rows":[row,row]
        }))
        .unwrap();
        let mut c = Controller::default();
        c.screen = Screen::Pitch;
        c.playback = Some(crate::timeline::Playback::new(timeline));
        let font = std::env::var_os("ONENIL_DESKTOP_FONT").expect("verified font");
        let mut actual = Renderer::new(Path::new(&font)).unwrap();
        actual.draw(&c);
        let mut expected = Renderer::new(Path::new(&font)).unwrap();
        expected.cell(0, 0, '0', 0x55ffff, 0x004000);
        let region: Vec<_> = (166..182)
            .flat_map(|y| {
                actual.pixels[y * WIDTH + 233..y * WIDTH + 242]
                    .iter()
                    .copied()
            })
            .collect();
        let mask: Vec<_> = (0..16)
            .flat_map(|y| expected.pixels[y * WIDTH..y * WIDTH + 9].iter().copied())
            .collect();
        assert_eq!(
            region, mask,
            "source selector2 must draw the original numbered digit0"
        );
    }
}
