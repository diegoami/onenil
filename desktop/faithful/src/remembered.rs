//! [designed:T260] What the screens remember between two visits, in one place kept for the program's life: the original's
//! static cells of the data segment (archaeology F700, `runs/T707`, read from the listing; the start values are the
//! executable's). No save, load, new game or week touches them.
use crate::{market_screen::Place, player_panel::View};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Remembered {
    /// The middle box of the main menu and the clubs' browsers (`DS:0D90`): 1 the club, 2 its staff, 3 its team.
    pub club_view: u8,
    /// The player panel's page (`DS:9A2A`): it starts on the skills; the player screen, the bid and the contract set the
    /// details.
    pub panel: View,
    /// The squads' bar (`DS:037E`), as the clubs' browsers use it. [designed] The Players screen keeps its own until
    /// `squad_screen.rs` reads this one.
    pub squad_bar: usize,
    /// New staff: the role (`DS:027F`), the list's top and bar (`DS:027C`, `027E`).
    pub staff_at: (usize, Place),
    /// The team tactics' row (`DS:0BEE`).
    pub tactics_row: usize,
    /// Game configuration's row, from 0 (`DS:0020`).
    pub configuration_menu: usize,
    /// The player screen's item (`DS:0CD4`) and his own tactics' row (`DS:0C74`).
    pub squad_items: (usize, usize),
    /// The youth player's position and the trial's length (`DS:12E0`, `DS:0BE8`).
    pub youth: (usize, usize),
}

impl Default for Remembered {
    fn default() -> Self {
        Self {
            club_view: 3,
            panel: View::Skills,
            squad_bar: 1,
            staff_at: (1, Place::default()),
            tactics_row: 1,
            configuration_menu: 0,
            squad_items: (1, 1),
            youth: (1, 1),
        }
    }
}
