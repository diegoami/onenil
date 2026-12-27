//! [confirmed: archaeology `static/1-0-exe/week.md` step 2, F158 items 2 and 3; `seg_0AB9_22.asm` EAB6-ED8C,
//! `seg_0AB9_21.asm` E479-E4C7 and E6D7-E73C, `seg_1998_03.asm` 1B99-1BCC, `seg_1B55_07.asm` 421A-42D2] The
//! matchday `0AB9:EAB6(week)`: the fixture list, its three passes and its tail.
//!
//! 1. The list (`1B55:421A`, F158 item 2): walking the clubs in `DS:D7D6` order, a club whose calendar entry for
//!    the week has an opponent and a venue nibble, and that is not yet paired, is listed, and it and its
//!    opponent are paired.
//! 2. Pass 1: for each listed club whose fixture is unplayed (`E479`) and flagged (`1998:1B99`: byte 0x3A of
//!    either club), `DS:D084` := the club.
//! 3. Pass 2 (the shown matches): the same fixtures, in list order: `E5EF(1)`, `E1F2`, `E679`.
//! 4. Pass 3: the unplayed fixtures that remain: `E5EF(0)`, `9CAC` for the club and its opponent, `E8F3`, `E679`.
//! 5. The tail: on a league week (schedule kind 0) `9840`; then for the clubs at table positions 81 ..= 176 that
//!    have no fixture, two draws `random(4) - 1` and `9CAC`, `1897(club, d086, d087)` (F199); on any other kind
//!    `E87A` (the cup tail).
//!
//! What the matches compute is the hooks': `E5EF` (T173), `E1F2` and `E679` (T174), `E8F3` (T171), `9840` and
//! `E87A` (T184), `9CAC` (T172, `computer_team::select_club`) and `1897` (T175, `squad_pass::Squads::pass_club`).
//! The default hooks refuse with the routine's address; the gate task (T182) wires the ported ones in. [designed] The
//! marking of a played fixture (the status nibble becomes 4: `E679` at E6D7-E73C) is `E679`'s: the result hook
//! must call `mark_played`, or pass 3 plays the fixture again. [designed] The progress bar, the key test of pass
//! 3 (`24BC:0C58`, which clears `D084`) and the message of `D084` are presentation; no key is pressed.
//!
//! The matchday's transients are the walk's own (`Report`): the list, `DS:D084`, and the match gate `DS:D6DD`,
//! which `E5EF` sets and which is an argument and a result here (the week's machine state is T237's).
use crate::week::{schedule_kind, team_repair};
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T170";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:EAB6";

const CLUBS: usize = 176;
const CALENDAR: usize = 174;
const FIRST_FOREIGN: usize = 81;

/// One listed fixture: the club the list names, its opponent (calendar byte +1) and the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fixture {
    /// The 1-based place in the list.
    pub index: usize,
    pub club: u8,
    pub opponent: u8,
    pub week: u8,
}

/// What a walk leaves: the list `DS:D4FC` and the byte `DS:D084`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub list: Vec<u8>,
    pub d084: u8,
}

/// The routines the matchday calls that other tasks port. The defaults refuse with the routine's address.
pub trait Hooks {
    /// [confirmed: the listing `0AB9:EAC1`-`EAC4`; archaeology T699] The matchday starts by clearing `DS:D144` and
    /// `D146`, the words [`Hooks::best_players`] reads.
    fn clear_best_players(&mut self) {}
    /// `DS:DD56`: 1 after a result screen, 0 once a match is set up and in a fresh program (archaeology T712).
    fn result_flag(&mut self) -> u8 {
        0
    }
    /// `DS:D142[1]`, `[2]`: the best player of each human manager's last match (`0AB9:B42E`), 0 when none was watched.
    fn best_players(&mut self) -> [u16; 2] {
        [0, 0]
    }
    /// [confirmed: F700] The current player panel while the week's boxes are shown.
    fn skills_panel(&self) -> Option<bool> {
        None
    }
    /// `0AB9:E5EF(shown)`: the preparation of a fixture; returns the match gate `DS:D6DD`.
    fn prepare(
        &mut self,
        _world: &mut GuestWorld,
        _fixture: &Fixture,
        _shown: bool,
    ) -> Result<u8, Unported> {
        Err(Unported("0AB9:E5EF"))
    }
    /// `0AB9:9CAC(club)`: the computer club's eleven (T172).
    fn selection(&mut self, _world: &mut GuestWorld, _club: u8) -> Result<(), Unported> {
        Err(Unported("0AB9:9CAC"))
    }
    /// `0AB9:E1F2(club, week)`: the shown match.
    fn shown_match(
        &mut self,
        _world: &mut GuestWorld,
        _rng: &mut GameRng,
        _fixture: &Fixture,
    ) -> Result<(), Unported> {
        Err(Unported("0AB9:E1F2"))
    }
    /// `0AB9:E8F3`: the headless match.
    fn headless_match(
        &mut self,
        _world: &mut GuestWorld,
        _rng: &mut GameRng,
        _fixture: &Fixture,
    ) -> Result<(), Unported> {
        Err(Unported("0AB9:E8F3"))
    }
    /// `0AB9:E679`: the result; it begins with `mark_played`.
    fn result(
        &mut self,
        _world: &mut GuestWorld,
        _rng: &mut GameRng,
        _fixture: &Fixture,
    ) -> Result<(), Unported> {
        Err(Unported("0AB9:E679"))
    }
    /// `0AB9:9840`: the league week's random events (bookings, injuries).
    fn league_events(
        &mut self,
        _world: &mut GuestWorld,
        _rng: &mut GameRng,
    ) -> Result<(), Unported> {
        Err(Unported("0AB9:9840"))
    }
    /// `1998:1897(club, goals for, goals against)` with the gate `DS:D6DD` (T175).
    fn squad_pass(
        &mut self,
        _world: &mut GuestWorld,
        _rng: &mut GameRng,
        _club: u8,
        _goals_for: u8,
        _goals_against: u8,
        _gate: u8,
    ) -> Result<(), Unported> {
        Err(Unported("1998:1897"))
    }
    /// `0AB9:E87A`: the cup weeks' tail, over the week's fixture list.
    fn cup_tail(
        &mut self,
        _world: &mut GuestWorld,
        _rng: &mut GameRng,
        _list: &[u8],
        _week: u8,
    ) -> Result<(), Unported> {
        Err(Unported("0AB9:E87A"))
    }
}

/// The ported routines and the unported hooks of the other tasks.
pub struct Native;
impl Hooks for Native {}

fn entry(world: &GuestWorld, club: usize, week: u8) -> [u8; 3] {
    // [confirmed: E479 E495] `[DS:D7CA] + 174 club + 3 week - 177`: 1-based club and week
    if club == 0 || club > CLUBS {
        return [0; 3];
    }
    let at = CALENDAR * (club - 1) + 3 * (usize::from(week).wrapping_sub(1));
    let region = world.region(Region::Clubs174);
    std::array::from_fn(|i| region.get(at + i).copied().unwrap_or(0))
}

/// `1B55:421A(week)`: the matchday's fixture list.
pub fn fixture_list(world: &GuestWorld, week: u8) -> Vec<u8> {
    let mut paired = [false; CLUBS + 1];
    let mut list = vec![];
    for place in 0..CLUBS {
        let club = world.u8(Region::TableOrder, place);
        let e = entry(world, usize::from(club), week);
        if club == 0 || usize::from(club) > CLUBS {
            continue;
        }
        if e[1] != 0 && e[2] & 0x0F != 0 && !paired[usize::from(club)] {
            paired[usize::from(club)] = true;
            if let Some(p) = paired.get_mut(usize::from(e[1])) {
                *p = true;
            }
            list.push(club);
        }
    }
    list
}

/// `0AB9:E479(club, week)`: a fixture to play: an opponent, a venue nibble and a status nibble of 1 or less.
pub fn unplayed(world: &GuestWorld, club: u8, week: u8) -> bool {
    let e = entry(world, usize::from(club), week);
    e[1] != 0 && e[2] & 0x0F != 0 && (e[2] >> 4) <= 1
}

/// `1998:1B99(club, opponent)`: byte 0x3A of either club's record is set.
pub fn flagged(world: &GuestWorld, club: u8, opponent: u8) -> bool {
    let flag = |c: u8| {
        usize::from(c) != 0
            && world
                .region(Region::Clubs62)
                .get(62 * (usize::from(c) - 1) + 0x3A)
                .copied()
                .unwrap_or(0)
                != 0
    };
    flag(club) || flag(opponent)
}

/// `0AB9:E679` at E6D7-E73C: after a match the status nibble of the listed club's entry and of its opponent's
/// becomes 4 (unless it is 8). The result hook calls this first.
pub fn mark_played(world: &mut GuestWorld, week: u8, club: u8) {
    let opponent = entry(world, usize::from(club), week)[1];
    for c in [club, opponent] {
        if c == 0 || usize::from(c) > CLUBS || week == 0 {
            continue;
        }
        let at = CALENDAR * (usize::from(c) - 1) + 3 * (usize::from(week) - 1) + 2;
        let third = world.u8(Region::Clubs174, at);
        if third >> 4 != 8 {
            world.set_u8(Region::Clubs174, at, (third & 0x0F) + 0x40);
        }
    }
}

/// `0AB9:EAB6(week)`. `gate` is the match gate `DS:D6DD` as the week found it; the hooks' `prepare` replaces it.
pub fn play_week(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    week: u8,
    gate: u8,
    hooks: &mut dyn Hooks,
) -> Result<Report, Unported> {
    hooks.clear_best_players();
    let mut gate = gate;
    let list = fixture_list(world, week);
    let fixture = |i: usize, world: &GuestWorld| {
        let club = list[i];
        Fixture {
            index: i + 1,
            club,
            opponent: entry(world, usize::from(club), week)[1],
            week,
        }
    };
    let mut d084 = 0u8;
    // pass 1
    for i in 0..list.len() {
        let f = fixture(i, world);
        if unplayed(world, f.club, week) && flagged(world, f.club, f.opponent) {
            d084 = f.club;
        }
    }
    // pass 2: the shown matches
    for i in 0..list.len() {
        let f = fixture(i, world);
        if unplayed(world, f.club, week) && flagged(world, f.club, f.opponent) {
            // [confirmed: the listing `E2FE`-`E300`: the team screen before kick-off] a human who opens it picks the
            // team there; else the headless week's repair (O8)
            let humans = [
                world.u8(Region::HumanClubs, 0),
                world.u8(Region::HumanClubs, 1),
            ];
            let human = [f.club, f.opponent]
                .iter()
                .any(|&c| c != 0 && humans.contains(&c));
            if !(human && crate::watch::asks_before_match()) {
                repair_human_teams(world, &f)?;
            }
            gate = hooks.prepare(world, &f, true)?;
            hooks.shown_match(world, rng, &f)?;
            // [confirmed: F380, E449] Earlier shown matches wait here; the last one's board
            // stays on screen while the rest of the fixtures are played.
            if f.club != d084 {
                crate::watch_boards::show_result();
            }
            hooks.result(world, rng, &f)?;
        }
    }
    // pass 3: the rest
    for i in 0..list.len() {
        let f = fixture(i, world);
        if unplayed(world, f.club, week) {
            repair_human_teams(world, &f)?;
            gate = hooks.prepare(world, &f, false)?;
            hooks.selection(world, f.club)?;
            hooks.selection(world, f.opponent)?;
            hooks.headless_match(world, rng, &f)?;
            hooks.result(world, rng, &f)?;
        }
    }
    // the tail
    let kind = schedule_kind(world, week).ok_or(Unported("DS:A26A (no 1-0.EXE attached)"))?;
    if kind == 0 {
        hooks.league_events(world, rng)?;
        for place in FIRST_FOREIGN..=CLUBS {
            let club = world.u8(Region::TableOrder, place - 1);
            if entry(world, usize::from(club), week)[1] != 0 {
                continue;
            }
            let goals_for = (rng.draw(world.image_mut(), 4, "0AB9:ED24") - 1) as u8;
            let goals_against = (rng.draw(world.image_mut(), 4, "0AB9:ED2F") - 1) as u8;
            hooks.selection(world, club)?;
            hooks.squad_pass(world, rng, club, goals_for, goals_against, gate)?;
        }
    }
    // [confirmed: F199 §4] `ED62` waits on the last short match's score before `E87A` can show the cup honours.
    crate::watch_boards::show_result();
    if kind != 0 {
        hooks.cup_tail(world, rng, &list, week)?;
    }
    Ok(Report { list, d084 })
}

/// [designed: owner O8, T241] before a fixture's preparation, a human club whose first eleven the original would refuse is repaired by
/// `first-eligible-remaining-v2` (`team_repair`): the headless week has nobody to choose.
fn repair_human_teams(world: &mut GuestWorld, f: &Fixture) -> Result<(), Unported> {
    let humans = [
        world.u8(Region::HumanClubs, 0),
        world.u8(Region::HumanClubs, 1),
    ];
    for club in [f.club, f.opponent] {
        if club != 0 && humans.contains(&club) {
            team_repair::repair_club(world, club)?;
        }
    }
    Ok(())
}

/// Step 2 of the week: `0AB9:EAB6` on the week the world holds, with the ported routines and the other
/// tasks' hooks unported. It stops at the first of those.
pub fn run(world: &mut GuestWorld, rng: &mut GameRng, inputs: &Inputs) -> Result<(), Unported> {
    run_with(world, rng, inputs, &mut Native)
}

/// [designed: T173] Step 2 with the hooks given (the machine's, `hooks::MachineHooks`).
pub fn run_with(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    _inputs: &Inputs,
    hooks: &mut dyn Hooks,
) -> Result<(), Unported> {
    let week = world.u8(Region::State, 0);
    play_week(world, rng, week, 0, hooks).map(|_| ())
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; the spec is `tools/diff/T170.py`): the walk on a
/// synthetic world with hooks that record the calls. The payload is `walk week seed kind` (`kind` the week's byte of the
/// schedule at `DS:A26A`, which the spec reads from archaeology's hex and the port's synthetic executable carries) then the table order (176),
/// the week's calendar entry of each club (176 x kind, opponent, third byte) and the clubs' byte 0x3A (176); the
/// answer is the list, `D084`, the calls in order and the seed at the end, in the oracle's tokens.
pub fn diff(input: &str) -> Option<String> {
    use onenil_campaign::world::{League, SAVE_SIZE};
    let mut words = input.split_whitespace();
    if words.next()? != "walk" {
        return None;
    }
    let n: Vec<u32> = words
        .map(|w| w.parse().ok())
        .collect::<Option<Vec<u32>>>()?;
    if n.len() != 3 + CLUBS + 3 * CLUBS + CLUBS {
        return None;
    }
    let (week, seed, kind) = (n[0] as u8, n[1] as u16, n[2] as u8);
    let mut save = vec![0u8; SAVE_SIZE];
    save[0] = 9;
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let pool = 40usize;
    let mut data = vec![0u8; 16_299 + pool + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(pool as u16).to_le_bytes());
    let exe = onenil_campaign::exe::Exe::synthetic(&[(0xA26A + usize::from(week), &[kind])]);
    let mut world = GuestWorld::load(save, League::new(data).ok()?)
        .ok()?
        .with_exe(std::sync::Arc::new(exe));
    for i in 0..CLUBS {
        world.set_u8(Region::TableOrder, i, n[3 + i] as u8);
        for k in 0..3 {
            let at = CALENDAR * i + 3 * (usize::from(week).wrapping_sub(1)) + k;
            if usize::from(week) >= 1 {
                world.set_u8(Region::Clubs174, at, n[3 + CLUBS + 3 * i + k] as u8);
            }
        }
        world.set_u8(Region::Clubs62, 62 * i + 0x3A, n[3 + 4 * CLUBS + i] as u8);
    }
    world.set_u16(Region::Seed, 0, seed);
    struct Trace(Vec<String>);
    impl Hooks for Trace {
        fn prepare(
            &mut self,
            _: &mut GuestWorld,
            f: &Fixture,
            shown: bool,
        ) -> Result<u8, Unported> {
            self.0.push(format!("P{}:{}", u8::from(shown), f.club));
            Ok(1)
        }
        fn selection(&mut self, _: &mut GuestWorld, club: u8) -> Result<(), Unported> {
            self.0.push(format!("C{club}"));
            Ok(())
        }
        fn shown_match(
            &mut self,
            _: &mut GuestWorld,
            _: &mut GameRng,
            f: &Fixture,
        ) -> Result<(), Unported> {
            self.0.push(format!("S{}:{}", f.club, f.week));
            Ok(())
        }
        fn headless_match(
            &mut self,
            _: &mut GuestWorld,
            _: &mut GameRng,
            f: &Fixture,
        ) -> Result<(), Unported> {
            self.0.push(format!("H{}", f.club));
            Ok(())
        }
        fn result(
            &mut self,
            w: &mut GuestWorld,
            _: &mut GameRng,
            f: &Fixture,
        ) -> Result<(), Unported> {
            self.0.push(format!("R{}", f.club));
            mark_played(w, f.week, f.club);
            Ok(())
        }
        fn league_events(&mut self, _: &mut GuestWorld, _: &mut GameRng) -> Result<(), Unported> {
            self.0.push("L".into());
            Ok(())
        }
        fn squad_pass(
            &mut self,
            _: &mut GuestWorld,
            _: &mut GameRng,
            club: u8,
            goals_for: u8,
            goals_against: u8,
            _: u8,
        ) -> Result<(), Unported> {
            self.0.push(format!("Q{club}:{goals_for}:{goals_against}"));
            Ok(())
        }
        fn cup_tail(
            &mut self,
            _: &mut GuestWorld,
            _: &mut GameRng,
            _: &[u8],
            _: u8,
        ) -> Result<(), Unported> {
            self.0.push("T".into());
            Ok(())
        }
    }
    let mut trace = Trace(vec![]);
    let mut rng = crate::guest_rng();
    let report = play_week(&mut world, &mut rng, week, 0, &mut trace).ok()?;
    let mut out: Vec<String> = vec![format!("N{}", report.list.len())];
    out.extend(report.list.iter().map(|c| format!("c{c}")));
    out.push(format!("D{}", report.d084));
    out.extend(trace.0);
    out.push(format!("W{}", world.u16(Region::Seed, 0)));
    Some(out.join(" "))
}
