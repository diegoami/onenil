//! [designed: T173; lane M owns this file] The matchday's `Hooks` over the machine (`season::machine::Machine`): the routines of
//! lane M, wired to the data segment's own cells. T173 wires `prepare` (`0AB9:E5EF`); T171 adds `headless_match` (`E8F3`) and T174
//! `shown_match` (`E1F2`) and `result` (`E679`); T174 wires `selection` (`9CAC`, T172), `squad_pass` (`1897`, T175) and `cup_tail` (`E87A`).
use crate::week::matchday::{Fixture, Hooks};
use crate::week::squad_pass::Squads;
use crate::week::{computer_team, cup_tail, headless, league_tail, prepare, result, shown};
use crate::{GameRng, SubstitutionRules, Unported};
use onenil_campaign::guest::GuestWorld;

/// The hooks over a machine's data segment (its plain cells; the saved blocks are the world's).
pub struct MachineHooks<'a> {
    pub ds: &'a mut [u8],
    /// The flag `E5EF` leaves in the caller's frame (`[frame - 7]`): the fixture's preparation was for a shown match.
    pub shown: bool,
    pub substitutions: SubstitutionRules,
}

impl Hooks for MachineHooks<'_> {
    fn clear_best_players(&mut self) {
        self.ds[0xD144..0xD148].fill(0);
    }

    fn result_flag(&mut self) -> u8 {
        self.ds[0xDD56]
    }

    /// [confirmed: F326 item 5] the words `DS:D142 + 2 m` of the segment.
    fn best_players(&mut self) -> [u16; 2] {
        [1, 2].map(|m| u16::from_le_bytes([self.ds[0xD142 + 2 * m], self.ds[0xD143 + 2 * m]]))
    }

    fn skills_panel(&self) -> Option<bool> {
        Some(self.ds[0x9A2A] != 0)
    }

    /// `0AB9:E5EF(shown)`: the preparation of the fixture; returns the match gate `DS:D6DD`.
    fn prepare(
        &mut self,
        world: &mut GuestWorld,
        fixture: &Fixture,
        shown: bool,
    ) -> Result<u8, Unported> {
        let cells = prepare::cells(world, fixture, shown);
        cells.write(self.ds);
        self.shown = shown;
        Ok(cells.gate)
    }

    /// `0AB9:E679`: the result (`result::post`); the goals, the gate and the cells `1126` reads are the machine's.
    fn result(
        &mut self,
        world: &mut GuestWorld,
        rng: &mut GameRng,
        fixture: &Fixture,
    ) -> Result<(), Unported> {
        result::post(world, rng, self.ds, fixture, self.shown)
    }

    /// `0AB9:9840`: the league week's random events (`league_tail::events`).
    fn league_events(&mut self, world: &mut GuestWorld, rng: &mut GameRng) -> Result<(), Unported> {
        league_tail::events(world, rng)
    }

    /// `0AB9:9CAC`: a computer club's selection (`computer_team::select_club`, F200, F375).
    fn selection(&mut self, world: &mut GuestWorld, club: u8) -> Result<(), Unported> {
        computer_team::select_club(world, club).map_err(Unported::from)
    }

    /// `1998:1897`: the pass over one club after a result (`squad_pass::Squads::pass_club`, F195).
    fn squad_pass(
        &mut self,
        world: &mut GuestWorld,
        rng: &mut GameRng,
        club: u8,
        goals_for: u8,
        goals_against: u8,
        gate: u8,
    ) -> Result<(), Unported> {
        Squads::new(world, rng)?.pass_club(club, goals_for.into(), goals_against.into(), gate);
        Ok(())
    }

    /// `0AB9:E87A`: the cup weeks' tail (`cup_tail::run`, F317).
    fn cup_tail(
        &mut self,
        world: &mut GuestWorld,
        rng: &mut GameRng,
        list: &[u8],
        week: u8,
    ) -> Result<(), Unported> {
        cup_tail::run(world, rng, list, week)
    }

    /// `0AB9:E8F3`: the headless match (`headless::play`).
    fn headless_match(
        &mut self,
        world: &mut GuestWorld,
        rng: &mut GameRng,
        fixture: &Fixture,
    ) -> Result<(), Unported> {
        headless::play(world, self.ds, rng, fixture)
    }

    /// `0AB9:E1F2`: the shown match, its prologue (`shown::play`) up to the first callee no finding reads.
    fn shown_match(
        &mut self,
        world: &mut GuestWorld,
        rng: &mut GameRng,
        fixture: &Fixture,
    ) -> Result<(), Unported> {
        shown::play_with_substitution_rules(world, self.ds, rng, fixture, self.substitutions)?;
        crate::watch::end(self.ds);
        Ok(())
    }
}
