//! [designed: T173; lane M owns this file] The matchday's `Hooks` over the machine (`season::machine::Machine`): the routines of
//! lane M, wired to the data segment's own cells. T173 wires `prepare` (`0AB9:E5EF`); T171 adds `headless_match` (`E8F3`) and T174
//! `shown_match` (`E1F2`) and `result` (`E679`); the routines still unported keep the trait's default (`Unported` with their address).
use crate::week::matchday::{Fixture, Hooks};
use crate::week::{headless, league_tail, prepare, result, shown};
use crate::{GameRng, Unported};
use onenil_campaign::guest::GuestWorld;

/// The hooks over a machine's data segment (its plain cells; the saved blocks are the world's).
pub struct MachineHooks<'a> {
    pub ds: &'a mut [u8],
    /// The flag `E5EF` leaves in the caller's frame (`[frame - 7]`): the fixture's preparation was for a shown match.
    pub shown: bool,
}

impl Hooks for MachineHooks<'_> {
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
        shown::play(world, self.ds, rng, fixture)
    }
}
