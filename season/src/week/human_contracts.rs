//! [designed: T191] The human's contracts in the week: the offer, the answer's postings, the release (F207). Owner: T191.
//!
//! [confirmed: archaeology F207, `runs/T210`] the contract screen `0AB9:C0A3` as a rule with the human's answer as a value:
//! the length, the offered and demanded wage codes, the clause, the signing fees and the rounds allowed (its draws, in order:
//! the length when the age does not exceed the rating byte, the two of the demanded code, the rounds), the acceptance test
//! `BEA4` (money, internationals, the chairman's `3875`), the posting (`R+0x3A += the fee`), the staff hire's bonus, the
//! release's pay-off, and the weekly pass over a human squad (`01EF:0000`). The screen itself is T202's.
//!
//! [designed] The wage table and the role table come from `GuestWorld::ds` (`finance::WageTables`, T237).
//! [confirmed: F387 item 1] [designed: owner-approved planning decision] The 10-week notice `06E8:3082` asks "offer him a contract (Y/N)"; the headless week
//! presses the oracle's key N, which does nothing (no screen, no mark, no draw). [confirmed: F479] A player under 18 whose
//! contract runs out is shown the wage screen `06E8:3B6B` and released. Unread, so stopped: `1B55:67BD` in the human's release
//! screen (`0AB9:A0A4`).
use super::contracts;
use super::finance::{self, WageTables};
use super::staff_ratings;
use crate::{GameRng, Inputs, Unported};
use onenil_campaign::guest::{GuestWorld, Region};

/// The task that ports this file.
pub const OWNER: &str = "T191";
/// The routine the first call reaches.
pub const ROUTINE: &str = "0AB9:C0A3";

const RECORD: usize = 0x5E;
const PENDING_CONTRACTS: usize = 0x3A;
/// [confirmed: F207 item 1] the signing fee is the wage word times 100.
const FEE_FACTOR: i32 = 100;
/// [confirmed: F207 item 4] a year of weeks.
const WEEKS_PER_YEAR: i32 = 0x3A;
const DEMAND_SHARE: i32 = 4;
/// [confirmed: F207 item 5] the chairman's margin over the overdraft facility.
const LIMIT_EXTRA: i32 = 20_000;

fn p8(id: usize, f: usize) -> usize {
    8 * id + f
}

fn p15(id: usize, f: usize) -> usize {
    15 * id + f
}

/// The state the contract screen starts with (`C0A3`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The length in years (1 ... 4).
    pub length: i32,
    /// The wage code offered.
    pub offered: u8,
    /// The wage code demanded.
    pub demanded: u8,
    /// The international clause flag.
    pub clause: bool,
    /// The signing fee offered and demanded.
    pub fee: i32,
    pub demanded_fee: i32,
    /// The confirmations allowed (`random(3) + 2`).
    pub rounds: u8,
}

/// What the human leaves the screen's fields as: the offer's fields as the keys changed them.
pub type Answer = Offer;

fn wage(t: &WageTables, code: u8) -> i32 {
    i32::from(t.wage(code))
}

/// [confirmed: F207 item 1, `1998:0D79`] the signing fee of a code.
pub fn fee(t: &WageTables, code: u8) -> i32 {
    i32::from(t.wage_words[usize::from(code)]) * FEE_FACTOR
}

/// [confirmed: F207 item 2 (C1BE-C1F7)] no fee when the contract has 0x3A weeks or more left and the player is the human's own.
pub fn signing_fee(t: &WageTables, code: u8, counter: u8, own_club: bool) -> i32 {
    if counter >= WEEKS_PER_YEAR as u8 && own_club {
        0
    } else {
        fee(t, code)
    }
}

/// [confirmed: F207 item 2, `0AB9:C0A3` C0A7-C22A] the screen's starting state for `pid`; `own_club` is whether he plays for the human's club.
pub fn new_offer(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &WageTables,
    pid: usize,
    own_club: bool,
) -> Offer {
    let age = world.u8(Region::Players8, p8(pid, 1));
    let r = world.u8(Region::Players8, p8(pid, 2));
    let code = world.u8(Region::Players8, p8(pid, 4));
    let p9 = world.u8(Region::Players15, p15(pid, 9));
    let counter = world.u8(Region::Players15, p15(pid, 0xC));
    let length = if age > r {
        1
    } else {
        rng.draw(world.image_mut(), 4, "0AB9:C11B") as i32
    };
    let offered = if counter <= 10 { code } else { code.max(p9) };
    let r1 = rng.draw(world.image_mut(), 6, "1B55:49F4") as i32;
    let r2 = rng.draw(world.image_mut(), 6, "1B55:49FC") as i32;
    let mut demanded = (i32::from(code) + r1 - r2).clamp(4, 255) as u8;
    if counter > 10 {
        demanded = demanded.max(offered);
    }
    let clause = world.u8(Region::Players15, p15(pid, 0xB)) & 1 == 1;
    let rounds = rng.draw(world.image_mut(), 3, "0AB9:C227") as u8 + 2;
    Offer {
        length,
        offered,
        demanded,
        clause,
        fee: signing_fee(t, code, counter, own_club),
        demanded_fee: signing_fee(t, demanded, counter, own_club),
        rounds,
    }
}

/// [confirmed: F207 item 3 (BDE3-BE43)] the keys 5 ... 12 add a signed word to the fee, kept within 0 ... 1,000,000.
pub fn step_fee(current: i32, step: i32) -> i32 {
    (current + step).clamp(0, 1_000_000)
}

/// [confirmed: F207 item 5, `1B55:3875`] the chairman refuses when the money available less the cost is below minus (the overdraft facility
/// plus 20,000).
pub fn chairman_refuses(world: &GuestWorld, m: usize, cost: i32) -> bool {
    let club = usize::from(world.u8(Region::HumanClubs, m - 1));
    chairman_refuses_with(world, m, cost, finance::overdraft_facility(world, club))
}

/// [`chairman_refuses`] with the club's overdraft facility already found (`364E`).
pub(crate) fn chairman_refuses_with(
    world: &GuestWorld,
    m: usize,
    cost: i32,
    facility: i32,
) -> bool {
    let limit = -(facility.wrapping_add(LIMIT_EXTRA));
    super::managers::balance(world, m).wrapping_sub(cost) < limit
}

/// Why an answer is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Money,
    Internationals,
    Chairman,
    /// The gate on a player of the human's own club (`BAF6`, `7B19`): it shows its notice and uses every round at once.
    OwnClub,
}

/// [confirmed: F207 item 4 (BEDC-BEFB), F345, F476 (T481), `0AB9:BAF6`, `1B55:7B19`] the gate on a player of `club`, the human's own: he is refused when
/// `p8[4] - 0x50` is greater than `265B(club)` (both signed words: equal passes). `BAF6` then shows its notice through `232A:0098` (which asks nothing and returns
/// the flag) and answers 1.
pub fn own_club_gate(world: &GuestWorld, pid: usize, club: usize) -> bool {
    let level = i16::from(world.u8(Region::Players8, p8(pid, 4)));
    level - 0x50 > staff_ratings::value(world, club as u8)
}

/// [confirmed: F207 item 4, `BEA4`] the acceptance test of one confirmation: the gate (a player of the human's own club), the money, the internationals, the chairman.
pub fn judge(
    world: &GuestWorld,
    t: &WageTables,
    m: usize,
    pid: usize,
    answer: &Answer,
    own_club: bool,
    extra: i32,
) -> Option<Refusal> {
    if own_club && own_club_gate(world, pid, usize::from(world.u8(Region::HumanClubs, m - 1))) {
        return Some(Refusal::OwnClub);
    }
    let offer_value = wage(t, answer.offered) * WEEKS_PER_YEAR + answer.fee / answer.length;
    let demand_value =
        wage(t, answer.demanded) * WEEKS_PER_YEAR + answer.demanded_fee / DEMAND_SHARE;
    if offer_value < demand_value {
        return Some(Refusal::Money);
    }
    let code = world.u8(Region::Players8, p8(pid, 4));
    let international = world.u8(Region::Players8, p8(pid, 5)) == 8;
    if code > 0xB4 && !answer.clause && !international {
        return Some(Refusal::Internationals);
    }
    let cost = (wage(t, answer.offered) * WEEKS_PER_YEAR)
        .wrapping_add(answer.fee)
        .wrapping_add(extra);
    if chairman_refuses(world, m, cost) {
        return Some(Refusal::Chairman);
    }
    None
}

/// [confirmed: F207 item 6 (C2D9-C331)] an accepted contract: the length in weeks, the code, the clause flag, the mark cleared (`6507`), and
/// the fee alone added to the manager's pending contracts.
pub fn sign(world: &mut GuestWorld, m: usize, pid: usize, answer: &Answer) {
    world.set_u8(
        Region::Players15,
        p15(pid, 0xC),
        (answer.length * WEEKS_PER_YEAR) as u8,
    );
    world.set_u8(Region::Players15, p15(pid, 0xD), 0);
    world.set_u8(Region::Players15, p15(pid, 9), answer.offered);
    let bits = world.u8(Region::Players15, p15(pid, 0xB));
    let bits = if answer.clause { bits | 1 } else { bits & !1 };
    world.set_u8(Region::Players15, p15(pid, 0xB), bits);
    let at = RECORD * (m - 1) + PENDING_CONTRACTS;
    let v = world.i32(Region::Managers, at).wrapping_add(answer.fee);
    world.set_i32(Region::Managers, at, v);
}

/// [confirmed: F207 item 2-6, `0AB9:C0A3(pid, extra)`] the contract screen: nothing for player 0; the offer; the human's answers
/// (`ask` gives the answer to each confirmation, `None` leaves the screen) until one is accepted or the rounds allowed are used.
/// Returns whether a contract was signed.
pub fn renegotiate(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &WageTables,
    m: usize,
    pid: usize,
    extra: i32,
    ask: &mut dyn FnMut(&Offer) -> Option<Answer>,
) -> Result<bool, Unported> {
    if pid == 0 {
        return Ok(false);
    }
    let human_club = usize::from(world.u8(Region::HumanClubs, m - 1));
    let own = usize::from(world.u8(Region::Players8, p8(pid, 0))) == human_club;
    // [confirmed: F582 item 1, `0AB9:C0C6`] a player below 18 is refused before the screen draws anything
    if world.u8(Region::Players8, p8(pid, 1)) < 18 {
        told(world, pid, None, crate::ask::Said::Under18);
        return Ok(false);
    }
    let mut offer = new_offer(world, rng, t, pid, own);
    for _ in 0..offer.rounds {
        // [designed: T202] the player at the screen when the week is played; else the caller's answer
        let question = crate::ask::Question::Contract {
            player: pid as u16,
            offer: offer.clone(),
        };
        let answer = match crate::ask::asked(&question, world) {
            Some(crate::ask::Reply::Contract(answer)) => Some(answer),
            Some(_) => None,
            None => ask(&offer),
        };
        let Some(answer) = answer else {
            return Ok(false);
        };
        match judge(world, t, m, pid, &answer, own, extra) {
            None => {
                told(world, pid, Some(&answer), crate::ask::Said::Accepted);
                over(world, pid, &answer, true);
                sign(world, m, pid, &answer);
                return Ok(true);
            }
            Some(refusal) => {
                told(
                    world,
                    pid,
                    Some(&answer),
                    crate::ask::Said::Refused(refusal),
                );
                // [confirmed: F582 item 4] the next round starts with the terms as left
                offer = answer;
                // [confirmed: F207 item 4, BF06-BF0D] a refusal by the club's own gate uses the rounds all at once
                if refusal == Refusal::OwnClub {
                    break;
                }
            }
        }
    }
    over(world, pid, &offer, false);
    Ok(false)
}

/// [confirmed: F624 section 1] the screen's message, for a player who is at it.
fn told(world: &GuestWorld, pid: usize, offer: Option<&Offer>, said: crate::ask::Said) {
    crate::ask::notice(
        crate::ask::Question::ContractTold {
            player: pid as u16,
            offer: offer.cloned(),
            said,
        },
        world,
    );
}

/// [confirmed: F624 section 1, `C2D9`-`C2F0`] the end screen.
fn over(world: &GuestWorld, pid: usize, offer: &Offer, agreed: bool) {
    crate::ask::notice(
        crate::ask::Question::ContractOver {
            player: pid as u16,
            offer: offer.clone(),
            agreed,
        },
        world,
    );
}

/// The default answer: the offer as it stands.
pub fn accept_default(offer: &Offer) -> Option<Answer> {
    Some(offer.clone())
}

/// [confirmed: F207 item 7, `0AB9:A123-A14E`] the release's pay-off: the wage of the code times the weeks left; nothing with none left.
pub fn payoff(t: &WageTables, code: u8, counter: u8) -> i32 {
    if counter == 0 {
        0
    } else {
        wage(t, code).wrapping_mul(i32::from(counter))
    }
}

/// [confirmed: F207 item 7, `0AB9:A0A4`] the release stops at `1B55:67BD` (the squad change, unread), before any change.
pub fn release(_world: &mut GuestWorld, _pid: usize) -> Result<(), Unported> {
    Err(Unported("1B55:67BD"))
}

/// [confirmed: F207 item 8, F563 item 1, `01EF:2D98`] the staff hire's bonus: 58 games of the new staff's cost per game (the
/// role table byte times the entry's rating byte, 16 bits); 0 for an empty entry and for one without a team (`2DA8`).
pub fn hire_bonus(world: &GuestWorld, t: &WageTables, staff: usize) -> i32 {
    if staff == 0 || world.u8(Region::Dcc8, 4 * staff) == 0 {
        return 0;
    }
    let role = usize::from(world.u8(Region::Dcc8, 4 * staff + 3));
    let rating = u16::from(world.u8(Region::Dcc8, 4 * staff + 2));
    i32::from(u16::from(t.role_cost[role]).wrapping_mul(rating)) * WEEKS_PER_YEAR
}

/// [confirmed: F207 item 8] a confirmed hire posts its bonus to the pending contracts of manager `m`.
pub fn post_hire(world: &mut GuestWorld, t: &WageTables, m: usize, staff: usize) {
    let at = RECORD * (m - 1) + PENDING_CONTRACTS;
    let v = world
        .i32(Region::Managers, at)
        .wrapping_add(hire_bonus(world, t, staff));
    world.set_i32(Region::Managers, at, v);
}

/// [confirmed: F207 item 9, F326 items 3-4 (T331, the routine run as machine code), `01EF:0000`] the weekly pass over one squad list of manager `m`: an empty
/// word is skipped and the walk goes on. For each player, first the sale list: marked for sale, the week's parity that of `p8[5]` and `p15[8]` above 0, he is
/// appended (`453D`; the player `DS:D142[k]`, already listed by `01B2`, is not: see `human_branch`). Then each contract above 0 falls by one; at 10 weeks the
/// notice `06E8:3082` is answered N (nothing happens); a contract that reaches 0 releases a player under 18 (`06E8:3B6B`) and for an older one opens the
/// contract screen (`ask`), marking him `p15[0xD] := 2` if no contract is signed. A stop restores the world.
pub fn squad_pass(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &WageTables,
    m: usize,
    ids: &[usize],
    ask: &mut dyn FnMut(&Offer) -> Option<Answer>,
    list: &mut Vec<u16>,
) -> Result<(), Unported> {
    squad_pass_listed(world, rng, t, m, ids, ask, list, [0, 0])
}

/// `squad_pass` with `DS:D142`: a marked player who is `D142[k]` is not listed by the parity rule (`k` 1 when his club is
/// the first human manager's, else 2: `0086`-`00AD`).
#[allow(clippy::too_many_arguments)]
fn squad_pass_listed(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &WageTables,
    m: usize,
    ids: &[usize],
    ask: &mut dyn FnMut(&Offer) -> Option<Answer>,
    list: &mut Vec<u16>,
    best: [u16; 2],
) -> Result<(), Unported> {
    let club = usize::from(world.u8(Region::HumanClubs, m - 1)).max(1);
    let words = (Region::Clubs62, 62 * (club - 1));
    pass_words(world, rng, t, m, ids, words, ask, list, best)
}

/// [confirmed: F479 item 5, F326 item 4, `06E8:3B6B` and `01EF:0141`-`0172`] the wage screen of a player under 18 whose
/// contract ran out: the demand draws `random(6)` twice (`49D7`, before any key). Signed at a code of at least the demand,
/// his byte `+0xD` is 1 and the code is written to `+9`. Left (the headless week's Esc, O13), `67BD` releases him: both
/// records and his word in the walked list are zeroed and the count of the manager's club falls by one.
fn leave_young(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    m: usize,
    pid: usize,
    word: (Region, usize),
) {
    let code = world.u8(Region::Players8, p8(pid, 4));
    let up = i32::from(rng.draw(world.image_mut(), 6, "1B55:49F4"));
    let down = i32::from(rng.draw(world.image_mut(), 6, "1B55:49FC"));
    let demanded = (i32::from(code) + up - down).clamp(4, 255) as u8;
    let question = crate::ask::Question::Trial {
        player: pid as u16,
        offered: code,
        demanded,
    };
    // below the demand the screen says "Not enough" and stays: it is asked again
    loop {
        match crate::ask::reply(question.clone(), world) {
            crate::ask::Reply::Wage(offered) if offered >= demanded => {
                crate::ask::notice(
                    crate::ask::Question::YouthSigned {
                        player: pid as u16,
                        wage: offered,
                    },
                    world,
                );
                world.set_u8(Region::Players15, p15(pid, 0xD), 1);
                world.set_u8(Region::Players15, p15(pid, 9), offered);
                return;
            }
            crate::ask::Reply::Wage(_) => {}
            _ => break,
        }
    }
    for k in 0..8 {
        world.set_u8(Region::Players8, p8(pid, k), 0);
    }
    for k in 0..15 {
        world.set_u8(Region::Players15, p15(pid, k), 0);
    }
    world.set_u16(word.0, word.1, 0);
    let club = usize::from(world.u8(Region::HumanClubs, m - 1));
    if club != 0 {
        let at = 62 * (club - 1) + 0x32;
        let size = world.u8(Region::Clubs62, at);
        world.set_u8(Region::Clubs62, at, size.wrapping_sub(1));
    }
}

/// `squad_pass_listed` over the list whose words start at `words` (`ids` are those words).
#[allow(clippy::too_many_arguments)]
fn pass_words(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &WageTables,
    m: usize,
    ids: &[usize],
    words: (Region, usize),
    ask: &mut dyn FnMut(&Offer) -> Option<Answer>,
    list: &mut Vec<u16>,
    best: [u16; 2],
) -> Result<(), Unported> {
    let backup = world.clone();
    let week = world.u8(Region::State, 0);
    let result = (|| {
        for (slot, &pid) in ids.iter().enumerate().filter(|(_, &id)| id != 0) {
            let (mark, fit, b5) = (
                world.u8(Region::Players15, p15(pid, 0xD)),
                world.u8(Region::Players15, p15(pid, 8)),
                world.u8(Region::Players8, p8(pid, 5)),
            );
            let k = usize::from(
                world.u8(Region::Players8, p8(pid, 0)) != world.u8(Region::HumanClubs, 0),
            );
            if contracts::listed_this_week(week, b5, mark, fit)
                && usize::from(best[k]) != pid
                && list.len() < contracts::LIST_MAX
            {
                list.push(pid as u16);
            }
            let counter = world.u8(Region::Players15, p15(pid, 0xC));
            if counter == 0 {
                continue;
            }
            world.set_u8(Region::Players15, p15(pid, 0xC), counter - 1);
            // [confirmed: F326 item 4] at ten weeks left the notice `3082`, and on yes the contract screen (headless N)
            if counter - 1 == 10 {
                let question = crate::ask::Question::TenWeeks { player: pid as u16 };
                if crate::ask::yes_or_no(question, true, world) {
                    renegotiate(world, rng, t, m, pid, 0, ask)?;
                }
            }
            if counter == 1 {
                let age = world.u8(Region::Players8, p8(pid, 1));
                if age < 18 {
                    leave_young(world, rng, m, pid, (words.0, words.1 + 2 * slot));
                    continue;
                }
                if !renegotiate(world, rng, t, m, pid, 0, ask)? {
                    world.set_u8(Region::Players15, p15(pid, 0xD), 2);
                }
            }
        }
        Ok(())
    })();
    if result.is_err() {
        *world = backup;
    }
    result
}

/// The human branch of the contracts pass (`01EF:0000`, the hook of `contracts::weekly_pass`): manager `m`'s first squad (the club's words)
/// and second squad (the game record's reserve words), with the default answer (the screen's answers come with T202), appending to the week's sale list.
/// [confirmed: F326 items 3-5, `01EF:021C`-`022C`, `0000` 0086-00AD] before the two passes the word `DS:D142[m]`, the best player
/// of the manager's last match (`0AB9:B42E`), is appended when it is not 0, whatever the week; the passes then do not list
/// him again. `best` is `[D142[1], D142[2]]` from the machine's cells (0 in a machine that never watched); the cell is not
/// in the save.
pub fn human_branch(
    world: &mut GuestWorld,
    rng: &mut GameRng,
    t: &WageTables,
    m: u8,
    list: &mut Vec<u16>,
    best: [u16; 2],
) -> Result<(), Unported> {
    let m = usize::from(m);
    let club = usize::from(world.u8(Region::HumanClubs, m - 1));
    let first: Vec<usize> = (0..20)
        .map(|k| usize::from(world.u16(Region::Clubs62, 62 * (club - 1) + 2 * k)))
        .collect();
    let second: Vec<usize> = (1..=20)
        .map(|s| usize::from(world.u16(Region::State, 0x28 * m + 0x2E + 2 * s)))
        .collect();
    let listed = best[(m - 1).min(1)];
    if listed != 0 && list.len() < contracts::LIST_MAX {
        list.push(listed);
    }
    squad_pass_listed(world, rng, t, m, &first, &mut accept_default, list, best)?;
    let reserve = (Region::State, 0x28 * m + 0x30);
    pass_words(
        world,
        rng,
        t,
        m,
        &second,
        reserve,
        &mut accept_default,
        list,
        best,
    )
}

/// The step's stop: the weekly pass is `contracts::weekly_pass`'s hook; this routine has no step of its own.
pub fn run(_world: &mut GuestWorld, _rng: &mut GameRng, _inputs: &Inputs) -> Result<(), Unported> {
    Err(Unported(ROUTINE))
}

/// The rule differential's entry (`tools/diff_rules.py`, T168; `tools/diff/T191.py`). Tags:
/// `contract age rating p8_4 p8_5 p15_9 counter clause seed funds bought contracts sold chair_rating rec33 place extra
/// a_length a_offered a_demanded_delta a_clause a_fee`: a player of another club, the default answer with the overrides
/// (`-1` keeps the field); `step fee key`; `payoff code counter`; `hire role rating`.
pub fn diff(input: &str) -> Option<String> {
    let mut it = input.split_whitespace();
    let tag = it.next()?;
    let v: Vec<i64> = it.map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let t = finance::diff_tables();
    match tag {
        "step" if v.len() == 2 => Some(step_fee(v[0] as i32, v[1] as i32).to_string()),
        "payoff" if v.len() == 2 => Some(payoff(&t, v[0] as u8, v[1] as u8).to_string()),
        "hire" if v.len() == 2 => {
            let mut w = super::blank_world();
            w.set_u8(Region::Dcc8, 4 * 3, 1); // a member of a team: the rule's other arm is `tools/diff/T257.py`'s
            w.set_u8(Region::Dcc8, 4 * 3 + 3, v[0] as u8);
            w.set_u8(Region::Dcc8, 4 * 3 + 2, v[1] as u8);
            Some(hire_bonus(&w, &t, 3).to_string())
        }
        "gate" if v.len() == 4 => {
            // level, the club's rank (+0x33), its place (+0x36), the first squad player's byte 5
            let mut w = super::blank_world();
            w.set_u8(Region::Players8, p8(1, 4), v[0] as u8);
            w.set_u8(Region::Clubs62, 0x33, v[1] as u8);
            w.set_u8(Region::Clubs62, 0x36, v[2] as u8);
            w.set_u16(Region::Clubs62, 0, 2);
            w.set_u8(Region::Players8, p8(2, 5), v[3] as u8);
            Some(u8::from(own_club_gate(&w, 1, 1)).to_string())
        }
        "contract" if v.len() == 20 => {
            let mut w = super::blank_world();
            let pid = 5usize;
            w.set_u8(Region::State, 3, 1);
            w.set_u8(Region::State, 4, 1);
            w.set_u8(Region::HumanClubs, 0, 1);
            w.set_u8(Region::Players8, p8(pid, 0), 2); // another club's player
            w.set_u8(Region::Players8, p8(pid, 1), v[0] as u8);
            w.set_u8(Region::Players8, p8(pid, 2), v[1] as u8);
            w.set_u8(Region::Players8, p8(pid, 4), v[2] as u8);
            w.set_u8(Region::Players8, p8(pid, 5), v[3] as u8);
            w.set_u8(Region::Players15, p15(pid, 9), v[4] as u8);
            w.set_u8(Region::Players15, p15(pid, 0xC), v[5] as u8);
            w.set_u8(Region::Players15, p15(pid, 0xB), v[6] as u8);
            w.set_i32(Region::Managers, 0x52, v[8] as i32);
            w.set_i32(Region::Managers, 0x32, v[9] as i32);
            w.set_i32(Region::Managers, 0x3A, v[10] as i32);
            w.set_i32(Region::Managers, 0x2A, v[11] as i32);
            w.set_u16(Region::Clubs62, 0x30, 1);
            w.set_u8(Region::Dcc8, 4 + 2, v[12] as u8);
            w.set_u8(Region::Clubs62, 0x33, v[13] as u8);
            w.set_u8(Region::Clubs62, 0x36, v[14] as u8);
            let mut rng = crate::guest_rng();
            rng.set_seed(w.image_mut(), v[7] as u16);
            let offer = new_offer(&mut w, &mut rng, &t, pid, false);
            let mut answer = offer.clone();
            if v[16] >= 0 {
                answer.length = v[16] as i32;
            }
            if v[17] >= 0 {
                answer.offered = v[17] as u8;
            }
            answer.demanded = (i32::from(answer.demanded) + v[18] as i32).clamp(0, 255) as u8;
            if v[19] >= 0 {
                answer.fee = v[19] as i32;
            }
            let verdict = judge(&w, &t, 1, pid, &answer, false, v[15] as i32);
            let word = match verdict {
                None => {
                    sign(&mut w, 1, pid, &answer);
                    "ok"
                }
                Some(Refusal::Money) => "money",
                Some(Refusal::Internationals) => "intl",
                Some(Refusal::Chairman) => "chair",
                Some(Refusal::OwnClub) => "gate",
            };
            Some(format!(
                "{} {} {} {} {} {} {} {} {} {}",
                offer.length,
                offer.offered,
                offer.demanded,
                u8::from(offer.clause),
                offer.fee,
                offer.rounds,
                word,
                w.u8(Region::Players15, p15(pid, 0xC)),
                w.i32(Region::Managers, PENDING_CONTRACTS),
                rng.seed(w.image())
            ))
        }
        _ => None,
    }
}
