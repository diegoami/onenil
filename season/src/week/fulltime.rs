//! [confirmed: archaeology F279 items 1-2 (`7D53`, `7DD3`), F327 (`E008`'s result), F380 item 6 (`E1F2`'s tail), F369 (`B570`, `B52C`); `1998:0C7A` and `0DAE` read in `seg_1998`]
//! The shown match between its halves and after it, for `DS:D074` set (Watch match off).
//!
//! Not reproduced (screens, sound, interrupts): `232A:022E`, the screen copies `26C9:0A12`, `1998:00CD`. `045C` keeps its own writes (`pause::line_up_screen`, F383).
use crate::week::computer_team;
use crate::week::generated::{self, Entry};
use crate::week::match_play::{drive, event};
use crate::week::pause::line_up_screen;
use crate::week::team_screen::team_screen;
use crate::{GameRng, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T174";
/// The routine that is the rule.
pub const ROUTINE: &str = "0AB9:7DD3";

const D6E4: usize = 0xD6E4;

fn word(ds: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([ds[at & 0xFFFF], ds[(at + 1) & 0xFFFF]])
}

fn set_word(ds: &mut [u8], at: usize, v: u16) {
    let b = v.to_le_bytes();
    ds[at & 0xFFFF] = b[0];
    ds[(at + 1) & 0xFFFF] = b[1];
}

/// The word `k` (1 ..= 20) of the club row of side `side`.
fn squad_word(world: &GuestWorld, ds: &[u8], side: usize, k: usize) -> u16 {
    let club = usize::from(word(ds, D6E4 + 2 * side));
    world.u16(
        Region::Clubs62,
        (62 * club + 2 * k).wrapping_sub(64) & 0xFFFF,
    )
}

fn is_human(world: &GuestWorld, club: u8) -> bool {
    club == world.u8(Region::HumanClubs, 0) || club == world.u8(Region::HumanClubs, 1)
}

/// `0AB9:7D53()`, then `7DD3()` up to its match driver: the half-time.
pub fn half_time(world: &mut GuestWorld, ds: &mut [u8], rng: &mut GameRng) -> Result<(), Unported> {
    // `7D53`
    ds[0xD0B8] = 0;
    if ds[0xD074] == 0 {
        generated::run(world, ds, rng, Entry::Pause)?;
    }
    ds[0xCF53] = 0;
    // `7DD3`: a rest for the tired
    for i in 1..=22usize {
        let id = usize::from(word(ds, 0xCCEF + 25 * i + 0xE));
        let at = 15 * id + 8;
        let fitness = world.u8(Region::Players15, at);
        if (1..=30).contains(&(fitness as i8)) {
            world.set_u8(Region::Players15, at, fitness + 2);
        }
    }
    ds[0xD0BA] = 1;
    line_up_screen(ds);
    // `7E12`: the pitch is kept aside while the statistics and the team screen are shown
    onenil_engine::watched_compiled::native::save_pitch(ds);
    if ds[0xD074] == 0 || crate::watch::match_open() {
        // [confirmed: F635 §4, F672 §1] `7E2A`: the statistics before the team screen, including after R.
        // The match that began watched still has its playback waiting for this board.
        crate::watch::statistics(ds);
    } else {
        crate::watch_boards::interval(world, ds);
    }
    if ds[0xD1CB] != 0 {
        // `D5D6(0)`, on O10's path, unless the human opens it, whether or not the match is watched
        if crate::watch::opens_at_half_time(ds) {
            crate::watch::team_screen_seen(false, world, ds);
            generated::run(world, ds, rng, Entry::TeamScreen)?;
            crate::watch::team_screen_seen(true, world, ds);
        } else {
            team_screen(world, ds)?;
        }
    }
    let side = usize::from(ds[0xD0AD] == 0);
    ds[0xD09F] = ds[0x0D56 + side].wrapping_add(10);
    set_word(ds, 0xD0BE, 0x50);
    Ok(())
}

/// The second half, then `E008`'s result: `D086`, the week's score byte of `club`, the extra time when the leg is drawn (not ported) and the watched match's result screen (not ported).
pub fn second_half(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    club: u8,
    week: u8,
    decider: impl Fn(&GuestWorld, u8, u8) -> Result<bool, Unported>,
) -> Result<(), Unported> {
    crate::week::match_play::drive_second(world, ds, rng)?;
    let score = [ds[0xD0C5], ds[0xD0C4]];
    ds[0xD086] = score[0];
    ds[0xD087] = score[1];
    // `232A:01C5`
    let at = 58 * (usize::from(club) - 1) + usize::from(week) - 1;
    world.set_u8(Region::Clubs58, at, (score[1] << 4).wrapping_add(score[0]));
    // [confirmed: F327 item 3] a drawn leg: extra time, then the shoot-out
    if ds[0x0D2A] != 0 && decider(world, club, week)? {
        // with `D074` set the halves are the short form's driver, the ports; the watched form runs from the generated code
        if crate::week::match_play::whole(world, ds) {
            generated::run(world, ds, rng, Entry::ExtraFirst)?;
            generated::run(world, ds, rng, Entry::ExtraSecond)?;
        } else {
            for first in [true, false] {
                extra_start(world, ds, rng, first, team_screen, drive)?;
            }
        }
        let score = [ds[0xD0C5], ds[0xD0C4]];
        ds[0xD086] = score[0];
        ds[0xD087] = score[1];
        world.set_u8(Region::Clubs58, at, (score[1] << 4).wrapping_add(score[0]));
        ds[0xD0B6] = 0;
        if decider(world, club, week)? {
            crate::watch_boards::penalty_notice(world, ds);
            generated::run(world, ds, rng, Entry::ShootOut)?;
            winner(world, ds, club, week);
        }
    }
    // the end of a watched match (a shoot-out leaves `DS:D074` 0 whatever the setting); any ordinary key then leaves the result screen
    if ds[0xD074] == 0 {
        if ds[0xD0C5] != ds[0xD0C4] {
            generated::run(world, ds, rng, Entry::Slot)?;
        }
        generated::run(world, ds, rng, Entry::Pause)?;
        generated::run(world, ds, rng, Entry::Best)?;
        result_screen(world, ds, rng)?;
    }
    Ok(())
}

/// [confirmed: the listing `E1AB`-`E1EC`] The result screen of a watched match: `DS:DD56` := 1, then a key at a time.
/// Return opens the team screen (`D5D6(1)`, which says CONTINUE), Space the list of events, which changes nothing, and
/// any other key leaves. [designed] With no key source, or no key, it is left at once. `P` (`E1D1`) is not ported.
fn result_screen(world: &mut GuestWorld, ds: &mut [u8], rng: &mut GameRng) -> Result<(), Unported> {
    loop {
        let shown = ds[0xDD56];
        match crate::watch::result_key(ds) {
            Some(crate::watch::Key::Return) => {
                ds[0xDD56] = 1;
                generated::run(world, ds, rng, Entry::ResultScreen)?;
                ds[0xDD56] = shown;
            }
            // the list of events changes nothing; [designed] there is no printer to print the commentary on
            Some(crate::watch::Key::Space | crate::watch::Key::P) => {}
            _ => return Ok(()),
        }
    }
}

/// [confirmed: F327 item 3, `E101`-`E18B`] The shoot-out's winner takes the high nibble 8 of the week's venue byte: the club when `D0C5` is above
/// `D0C4`, else (a level score included) the opponent of its calendar entry.
fn winner(world: &mut GuestWorld, ds: &[u8], club: u8, week: u8) {
    let entry = |c: u8| 174 * (usize::from(c) - 1) + 3 * (usize::from(week) - 1);
    let mine = entry(club);
    let at = if ds[0xD0C5] > ds[0xD0C4] {
        mine + 2
    } else {
        entry(world.u8(Region::Clubs174, mine + 1)) + 2
    };
    let venue = world.u8(Region::Clubs174, at);
    world.set_u8(Region::Clubs174, at, (venue & 0x0F).wrapping_add(0x80));
}

/// The team screen and the match driver as the extra time's starts call them (the differential puts markers here).
pub type Screen = fn(&mut GuestWorld, &mut [u8]) -> Result<(), Unported>;
pub type Driver = fn(&mut GuestWorld, &mut [u8], &mut GameRng) -> Result<(), Unported>;

/// [confirmed: F276 item 1, `seg_0AB9_13.asm` 7E73-7EEF] `0AB9:7E73` (`first`) and `7EBE`, the two starts of the extra
/// time: the first sets the clock (31 minutes left, 89 played, the half ending at 15) and posts the event `3E`
/// (`1E14`); both set `D0BA`, open the team screen when `D1CB` (O10), take the kick-off record and run `7C3F`.
pub fn extra_start(
    world: &mut GuestWorld,
    ds: &mut [u8],
    rng: &mut GameRng,
    first: bool,
    screen: Screen,
    driver: Driver,
) -> Result<(), Unported> {
    if first {
        set_word(ds, 0xD0AE, 0x1F);
        set_word(ds, 0xD0B2, 0x59);
        ds[0xD0B9] = 0;
        ds[0xD0AC] = 0x0F;
        set_word(ds, 0xD0B0, 0);
        event(world, ds, 1, 0, 0, 0x3E);
    }
    ds[0xD0BA] = 1;
    if ds[0xD1CB] != 0 {
        if crate::watch_boards::presenting() {
            generated::run(world, ds, rng, Entry::ExtraTeam { first })?;
        } else {
            screen(world, ds)?;
        }
    }
    // `7E73` takes the side `D0AD`, `7EBE` the other
    let side = if first {
        isize::from(ds[0xD0AD] as i8)
    } else {
        isize::from(ds[0xD0AD] == 0)
    };
    ds[0xD09F] = ds[(0x0D56isize + side) as usize & 0xFFFF].wrapping_add(10);
    driver(world, ds, rng)
}

/// `0AB9:B570()` (F369): each player takes the form the match left in `DS:D197`; a player of kind 0xD who did not score and whose score word is below 5000 loses 3.
fn keep_form(world: &mut GuestWorld, ds: &[u8]) {
    for side in 0..2usize {
        for k in 1..=20usize {
            let id = usize::from(squad_word(world, ds, side, k));
            if id != 0 {
                world.set_u8(Region::Players15, 15 * id + 6, ds[0xD197 + 20 * side + k]);
            }
        }
    }
    for side in 0..2usize {
        for k in 1..=11usize {
            let id = squad_word(world, ds, side, k);
            if id == 0
                || world.u8(Region::Players8, 8 * usize::from(id) + 6) != 0xD
                || word(ds, 0xD146 + 40 * side + 2 * k) as i16 >= 0x1388
            {
                continue;
            }
            // `B52C`: he is in no entry of his side's goal list
            let scored = (1..=11).any(|j| word(ds, 0xD0E3 + 0x21 * side + 3 * j) == id);
            if !scored {
                let at = 15 * usize::from(id) + 6;
                let form = (world.u8(Region::Players15, at) as i8).wrapping_sub(3);
                world.set_u8(Region::Players15, at, form.clamp(1, 0x20) as u8);
            }
        }
    }
}

/// `1998:0C7A()`: each computer side returns to its club's own strategy, order and positions.
fn restore_computer_sides(world: &mut GuestWorld, ds: &[u8]) -> Result<(), Unported> {
    for side in 0..2usize {
        let club = ds[D6E4 + 2 * side];
        if is_human(world, club) {
            continue;
        }
        for k in 1..=20usize {
            let id = usize::from(squad_word(world, ds, side, k));
            world.set_u8(Region::Players15, 15 * id + 0xA, 0);
        }
        let tables = computer_team::Tables::read(world)?;
        let formation = computer_team::formation_index(world, club);
        computer_team::set_strategy_byte(world, club, tables.formation_byte(formation))
            .map_err(Unported::from)?;
        computer_team::sort_club(world, club).map_err(Unported::from)?;
        for k in 1..=11usize {
            let position = world
                .ds(0x9404 + 14 * usize::from(formation) + k, 1)
                .ok_or(Unported("DS:9404 (no 1-0.EXE attached)"))?[0];
            let id = usize::from(squad_word(world, ds, side, k));
            world.set_u8(Region::Players8, 8 * id + 6, position);
        }
    }
    Ok(())
}

/// `E1F2`'s tail after `E008`: `045C`, `B570`, `0C7A`, `D18` and `D91` := 0.
pub fn tail(world: &mut GuestWorld, ds: &mut [u8]) -> Result<(), Unported> {
    crate::watch_boards::keep_result(world, ds);
    line_up_screen(ds);
    keep_form(world, ds);
    restore_computer_sides(world, ds)?;
    ds[0x0D18] = 0;
    ds[0x0D91] = 0;
    Ok(())
}
