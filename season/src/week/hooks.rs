//! [designed: T173; lane M owns this file] The matchday's `Hooks` over the machine (`season::machine::Machine`): the routines of
//! lane M, wired to the data segment's own cells. T173 wires `prepare` (`0AB9:E5EF`); T171 adds `headless_match` (`E8F3`) and T174
//! `shown_match` (`E1F2`) and `result` (`E679`); the routines still unported keep the trait's default (`Unported` with their address).
use crate::week::matchday::{Fixture, Hooks};
use crate::week::{headless, prepare, result, shown};
use crate::{GameRng, Unported};
use onenil_campaign::guest::GuestWorld;

/// The hooks over a machine's data segment (its plain cells; the saved blocks are the world's).
pub struct MachineHooks<'a> {
    pub ds: &'a mut [u8],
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
        Ok(cells.gate)
    }

    /// `0AB9:E679`: the result, as far as findings read it (`result::post`); the goals are the cells the match left.
    fn result(
        &mut self,
        world: &mut GuestWorld,
        _rng: &mut GameRng,
        fixture: &Fixture,
    ) -> Result<(), Unported> {
        let played = result::Played {
            d086: self.ds[prepare::D086],
            d087: self.ds[prepare::D086 + 1],
            gate: self.ds[prepare::GATE],
            d075: self.ds[result::D075],
        };
        result::post(world, fixture, &played)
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
