//! [designed:T260] What the screens remember between two visits, in one place kept for the program's life: the original's
//! static cells of the data segment (archaeology F700, `runs/T707`; the start values are the executable's). No week
//! touches them but as the original's own code does: each machine a screen or a week runs on is given them, and they are
//! read back from it. The original loads a game only as it starts, so a load or a new game begins them again.
use crate::{market_screen::Place, player_panel::View};
use onenil_season::machine::Machine;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Remembered {
    /// The middle box of the main menu and the clubs' browsers (`DS:0D90`): 1 the club, 2 its staff, 3 its team.
    pub club_view: u8,
    /// The player panel's page (`DS:9A2A`): it starts on the skills; the player screen, the bid and the contract set the
    /// details.
    pub panel: View,
    /// The squads' bar (`DS:037E`): the Players screen, the clubs' browsers' squads and the team screen before a match.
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

impl Remembered {
    /// Into the machine's data segment, at the original's addresses.
    pub fn put(&self, machine: &mut Machine) {
        let byte = |value: usize| value as u8;
        machine.set_u8(0x0D90, self.club_view);
        machine.set_u8(0x9A2A, u8::from(self.panel == View::Skills));
        machine.set_u8(0x037E, byte(self.squad_bar));
        machine.set_u8(0x027F, byte(self.staff_at.0));
        machine.set_u16(0x027C, self.staff_at.1.top as u16);
        machine.set_u8(0x027E, byte(self.staff_at.1.row));
        machine.set_u8(0x0BEE, byte(self.tactics_row));
        machine.set_u8(0x0020, byte(self.configuration_menu + 1));
        machine.set_u8(0x0CD4, byte(self.squad_items.0));
        machine.set_u8(0x0C74, byte(self.squad_items.1));
        machine.set_u8(0x12E0, byte(self.youth.0));
        machine.set_u8(0x0BE8, byte(self.youth.1));
    }

    /// Back from a machine something ran on.
    pub fn take(&mut self, machine: &Machine) {
        let at = |offset: usize| usize::from(machine.u8(offset)).max(1);
        self.club_view = at(0x0D90) as u8;
        self.panel = if machine.u8(0x9A2A) == 0 {
            View::Details
        } else {
            View::Skills
        };
        self.squad_bar = at(0x037E);
        self.staff_at = (
            at(0x027F),
            Place {
                top: usize::from(machine.u16(0x027C)).max(1),
                row: at(0x027E),
            },
        );
        self.tactics_row = at(0x0BEE);
        self.configuration_menu = at(0x0020) - 1;
        self.squad_items = (at(0x0CD4), at(0x0C74));
        self.youth = (at(0x12E0), at(0x0BE8));
    }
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
