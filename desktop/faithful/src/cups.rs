//! [confirmed: archaeology F644, F256-F259, F216] The cup screens (`01EF:48DB`): eleven pages, their keys, and rows 1 to 24
//! of each. Row 25 is the frame's and is not drawn here.
//!
//! The first pages (1, 3, 5, 7, 9) list the week's home ties of one cup in the table's order; the second pages (2, 4, 6, 8,
//! 10) the rounds in boxes; page 11 the European Cup's two group tables.
use crate::original_screen::{
    club_name, entry, fields, goals_at, result, score, table_numbers, whole_league, Page,
};
use onenil_campaign::{exe::Exe, guest::Region, world::World};

/// A first page: the cup's kind, the week of its ties and the week of their second legs.
struct First {
    kind: u8,
    week: u8,
    second: Option<u8>,
}

/// [confirmed: F644 §1] the pages 1, 3, 5, 7 and 9: League Cup, FA Cup, UEFA, Cup Winners' and European Cups.
fn first(page: u8) -> Option<First> {
    let (kind, week, second) = match page {
        1 => (3, 8, None),
        3 => (4, 23, None),
        5 => (8, 10, Some(12)),
        7 => (7, 10, Some(12)),
        9 => (6, 10, Some(12)),
        _ => return None,
    };
    Some(First { kind, week, second })
}

/// [confirmed: F257 item 1] rows 1 to 24 are filled blank before anything is printed.
fn blank() -> Page {
    let mut screen = Page::default();
    for row in 1..=24 {
        screen.print(row, 1, &[b' '; 80], 0);
    }
    screen
}

/// The first page `page` (1, 3, 5, 7 or 9) as the world's calendar holds it.
pub fn first_page(exe: &Exe, world: &World, page: u8) -> Option<Page> {
    ties_page(exe, world, &first(page)?)
}

/// [confirmed: F257, `06E8:14E6`] a first round's list.
fn ties_page(exe: &Exe, world: &World, cup: &First) -> Option<Page> {
    if !whole_league(world) {
        return None;
    }
    let mut screen = blank();
    screen.print(2, 1, &title(exe, cup.kind, cup.week)?, 7);
    let (mut row, mut column) = (5usize, 19usize);
    for &club in world.table_order() {
        if club == 0 {
            continue;
        }
        let (opponent, status) = entry(world, club, cup.week)?;
        // [confirmed: F257 item 2] a home game of the page's cup
        if opponent == 0 || status & 0xF != 1 || kind_of(world, club, cup.week) != cup.kind {
            continue;
        }
        row += 1;
        if row > 21 {
            // [confirmed: F257 item 2] from the third column on the rows are written over the second
            (row, column) = (6, 59);
        }
        tie(&mut screen, exe, world, cup, row, column, (club, opponent))?;
        if cup.second.is_some() {
            row += 1;
        }
    }
    Some(screen)
}

fn kind_of(world: &World, club: u8, week: u8) -> u8 {
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    world.save_bytes()[Region::Clubs174.range()][at]
}

/// [confirmed: F216 items 4 and 5] a tie's match line and, with two legs, its leg line below. The match line holds the
/// aggregate once the second leg is played, the first leg's score before it.
fn tie(
    screen: &mut Page,
    exe: &Exe,
    world: &World,
    cup: &First,
    row: usize,
    column: usize,
    (home, away): (u8, u8),
) -> Option<()> {
    let played = |club: u8, week: u8| entry(world, club, week).is_some_and(|e| e.1 >> 4 > 1);
    let one = played(home, cup.week).then(|| score(world, home, cup.week));
    // [confirmed: `1B55:1972`, `199A`] the second leg is read from the opponent's record, its sides crossed
    let two = cup
        .second
        .filter(|&week| played(home, week))
        .map(|week| score(world, away, week));
    // the aggregate adds the home club's own record of that week: its goals, then its opponent's
    let shown = match (one, cup.second.filter(|_| two.is_some())) {
        (Some(one), Some(week)) => {
            let own = score(world, home, week);
            Some((one.0 + own.0, one.1 + own.1))
        }
        (one, _) => one,
    };
    fields(screen, exe, world, row, home, away, column)?;
    let marked = cup.second.unwrap_or(cup.week);
    result(screen, exe, world, row, column, shown, (home, away), marked)?;
    if cup.second.is_some() {
        // [confirmed: `1B55:18BB`] the two labels are the routine's own strings
        screen.print(row + 1, column - 17, &label(exe, 0x18A3)?, 5);
        screen.print(row + 1, column, &label(exe, 0x18AF)?, 5);
        if let Some(goals) = one {
            goals_at(screen, exe, row + 1, column - 8, goals)?;
        }
        if let Some(goals) = two {
            goals_at(screen, exe, row + 1, column + 9, goals)?;
        }
    }
    Some(())
}

/// [confirmed: F216 item 3, `1B55:12B1`, `11C2`] a page's title: the competition's name (`DS:0F30 + 16 kind`), a space and
/// the round's name by the week (the routine's own strings; "Final" for the Cup Winners' Cup alone), cut at 30.
pub(crate) fn title(exe: &Exe, kind: u8, week: u8) -> Option<Vec<u8>> {
    let mut out = crate::original_screen::text(exe, 0x0F30 + 16 * usize::from(kind))?;
    out.push(b' ');
    let round = match week {
        8 | 10 | 12 | 23 => Some(0x1189),
        14 | 20 | 22 | 29 => Some(0x1191),
        18 | 35 => Some(0x1199),
        25 | 27 | 33 | 41 => Some(0x11A1),
        31 | 39 | 43 | 46 => Some(0x11B0),
        37 | 48 | 51 | 53 | 57 if kind == 7 => Some(0x11BC),
        _ => None,
    };
    if let Some(at) = round {
        out.extend(label(exe, at)?);
    }
    out.truncate(30);
    Some(out)
}

/// A string of the code segment `1B55`, from the player's executable.
fn label(exe: &Exe, offset: usize) -> Option<Vec<u8>> {
    crate::original_screen::code_text(exe, offset)
}

/// The kind of the second pages 2, 4, 6, 8 and 10 (`06E8:1B31`).
fn second_kind(page: u8) -> Option<u8> {
    match page {
        2 => Some(3),
        4 => Some(4),
        6 => Some(8),
        8 => Some(7),
        10 => Some(6),
        _ => None,
    }
}

/// [confirmed: F258 item 2, `06E8:1746`] a round's box: the ties of `cup`'s week, home or neutral, in the table's order
/// from the row after `row` in `column`, a neutral one listed once, under the box's title.
#[allow(clippy::too_many_arguments)]
fn round(
    screen: &mut Page,
    exe: &Exe,
    world: &World,
    cup: &First,
    week: u8,
    row: usize,
    column: usize,
) -> Option<()> {
    let mut listed = Vec::new();
    let mut at = row;
    let mut any = false;
    for &club in world.table_order() {
        if club == 0 || listed.contains(&club) {
            continue;
        }
        let (opponent, status) = entry(world, club, cup.week)?;
        if opponent == 0 || status & 0xF == 0 || kind_of(world, club, cup.week) != cup.kind {
            continue;
        }
        // [confirmed: F258 item 2] the original clears the opponent's venue while the box is listed, and restores it
        if status & 0xF == 2 {
            listed.push(opponent);
        }
        any = true;
        at += 1;
        tie(screen, exe, world, cup, at, column, (club, opponent))?;
        if cup.second.is_some() {
            at += 1;
        }
    }
    // [confirmed: F258 item 2] the European Cup's title only for the weeks 20 and 57
    if any && (cup.kind != 6 || week == 20 || week == 57) {
        screen.print(row - 1, column - 18, &title(exe, cup.kind, cup.week)?, 7);
    }
    Some(())
}

/// A second page in the game week the world stands at: 2, 4, 6, 8 or 10, as the menu shows it (flag 0).
pub fn second_page(exe: &Exe, world: &World, page: u8) -> Option<Page> {
    rounds_page(exe, world, page, false)
}

/// [confirmed: F258] `1B31(kind, flag)`.
fn rounds_page(exe: &Exe, world: &World, page: u8, flag: bool) -> Option<Page> {
    let kind = second_kind(page)?;
    if !whole_league(world) {
        return None;
    }
    let now = world.week();
    let mut screen = blank();
    let boxed = |screen: &mut Page, week: u8, second: u8, row: usize, column: usize| {
        let cup = First {
            kind,
            week,
            second: (second != 0).then_some(second),
        };
        round(screen, exe, world, &cup, week, row, column)
    };
    let byte = |at: usize| exe.ds(at, 1).map(|b| b[0]);
    match kind {
        // [confirmed: F258 item 3, `06E8:188E`] five rounds of one match; a round shows when the one before is due
        3 | 4 => {
            let weeks = if kind == 3 { 0x033C } else { 0x0342 };
            for k in 1..=5usize {
                if k == 1 || byte(weeks + k - 2)? <= now {
                    let (row, column) = (byte(0x0347 + k)?, byte(0x034D + k)?);
                    boxed(
                        &mut screen,
                        byte(weeks + k - 1)?,
                        0,
                        row.into(),
                        column.into(),
                    )?;
                }
            }
        }
        // [confirmed: F258 item 5, `06E8:1AAA`] the European Cup's first round, its groups, its final
        6 => {
            let group_week = byte(0xA26A + usize::from(now))? == 5 && now > 22 && now < 57;
            if group_week && !flag {
                screen.stored(exe, 0x59A6)?;
            }
            boxed(&mut screen, 20, 22, 2, 19)?;
            groups(&mut screen, exe, world)?;
            if now >= 53 {
                boxed(&mut screen, 57, 0, 23, 19)?;
            }
        }
        // [confirmed: F258 item 4, `06E8:192D`] four rounds of two legs; the Cup Winners' final is one match
        _ => {
            for (from, week, second, row, column) in [
                (12, 20, 22, 2, 19),
                (22, 27, 33, 2, 59),
                (33, 39, 43, 13, 59),
                (43, 48, 53, 21, 59),
            ] {
                if now >= from {
                    let second = if week == 48 && kind == 7 { 0 } else { second };
                    boxed(&mut screen, week, second, row, column)?;
                }
            }
        }
    }
    Some(screen)
}

/// The eight clubs of the European Cup's groups (`DS:DCA6 ...`), group A first.
fn group_clubs(world: &World) -> Option<[u8; 8]> {
    world.save_bytes()[Region::Dca6.range()].try_into().ok()
}

/// [confirmed: F258 item 5, `06E8:19F3`] the two groups' matches in column 59: for each group week the clubs at home, from
/// the row 1 for group A and 13 for group B.
fn groups(screen: &mut Page, exe: &Exe, world: &World) -> Option<()> {
    let clubs = group_clubs(world)?;
    for (first, mut row) in [(0usize, 0usize), (4, 12)] {
        // [confirmed: F258] the test is on the byte before the group's: `DS:DCA5 + g`
        if clubs[first] == 0 {
            continue;
        }
        for k in 1..=6usize {
            let week = exe.ds(0xA25B + k, 1)?[0];
            for &club in &clubs[first..first + 4] {
                if club == 0 || entry(world, club, week)?.1 & 0xF != 1 {
                    continue;
                }
                let (opponent, _) = entry(world, club, week)?;
                row += 1;
                let cup = First {
                    kind: 6,
                    week,
                    second: None,
                };
                tie(screen, exe, world, &cup, row, 59, (club, opponent))?;
            }
        }
    }
    Some(())
}

/// [confirmed: F259, `01EF:487C`, `47EE`] page 11: the frame `DS:5666` and the two group tables. Nothing of either before
/// the draw has collected its first club.
pub fn tables_page(exe: &Exe, world: &World) -> Option<Page> {
    if !whole_league(world) {
        return None;
    }
    let image = world.save_bytes();
    let clubs = group_clubs(world)?;
    let mut screen = Page::default();
    screen.stored(exe, 0x5666)?;
    if clubs[0] == 0 {
        return Some(screen);
    }
    let order = &image[Region::Dcae.range()];
    let records = &image[Region::Dcb6.range()];
    for (first, at) in [(0usize, 0x02BD), (4, 0x02BC)] {
        let top = usize::from(exe.ds(at, 1)?[0]);
        for k in 0..4usize {
            let position = usize::from(order[first + k]);
            let (Some(&club), Some(record)) = (
                clubs.get(position.wrapping_sub(1)),
                records.get(12 * position.wrapping_sub(1)..12 * position),
            ) else {
                continue;
            };
            let row = top + k;
            let attribute = club_name(&mut screen, exe, world, club, row, 7)?;
            let word = |at: usize| u16::from_le_bytes([record[at], record[at + 1]]);
            table_numbers(
                &mut screen,
                row,
                attribute,
                [0, 2, 4, 6, 3, 5, 7, 8, 10, 1].map(|at| {
                    if at >= 8 {
                        word(at)
                    } else {
                        u16::from(record[at])
                    }
                }),
            );
        }
    }
    Some(screen)
}

/// The page `page`, 1 to 11: rows 1 to 24 as the page draws them, and row 25 from the frame (`DS:76E6`, decoded when the
/// screen opens; `DS:5666` for page 11).
pub fn page(exe: &Exe, world: &World, page: u8) -> Option<Page> {
    let mut shown = match page {
        1 | 3 | 5 | 7 | 9 => first_page(exe, world, page)?,
        // [confirmed: the routine run, `t201_cups.rs`] the browsed tables keep the pages' row 25 too
        11 => tables_page(exe, world)?,
        _ => second_page(exe, world, page)?,
    };
    let mut frame = Page::default();
    frame.stored(exe, 0x76E6)?;
    for column in 1..=80 {
        let (code, attribute) = frame.at(25, column);
        shown.print(25, column, &[code], attribute);
    }
    Some(shown)
}

/// [confirmed: F644 §3, F256] the page a key leads to from `page` in the game week the world stands at; `None` when it
/// leaves. `key` is the original's code, or a letter's character: Return and PgDn count as Down, PgUp and Delete and
/// Backspace as Up; arrows wrap; L, F, U, C and E go to the first pages; Home to page 1 and End to page 11, or to 1
/// before its week; a page not yet there (`DS:02BD + page`) is stepped over in the key's direction.
pub fn next_page(exe: &Exe, page: u8, key: u8, week: u8) -> Option<u8> {
    let key = match key {
        2 | 12 => 6,
        11 | 14 | 15 => 5,
        other => other,
    };
    if key == 1 {
        return None;
    }
    let shown = |page: u8| {
        exe.ds(0x02BD + usize::from(page), 1)
            .is_some_and(|from| from[0] <= week)
    };
    let letter = match key.to_ascii_uppercase() {
        b'L' => Some(1),
        b'F' => Some(3),
        b'U' => Some(5),
        b'C' => Some(7),
        b'E' => Some(9),
        _ => None,
    };
    let mut page = letter.unwrap_or(page);
    let step: u8 = match key {
        5 | 7 => 10,
        6 | 8 => 1,
        9 => return Some(1),
        10 => return Some(if shown(11) { 11 } else { 1 }),
        _ => 0,
    };
    let turned = |page: u8| (page - 1 + step) % 11 + 1;
    page = turned(page);
    for _ in 0..11 {
        if shown(page) {
            break;
        }
        page = turned(page);
    }
    Some(page)
}

/// A screen the week handler draws in a cup week (flag 1), which waits for a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drawn {
    /// `15E2(week, kind, 1)`: the League or FA Cup's first round: any key ends it.
    Round { kind: u8, week: u8 },
    /// `1615(kind, 1)`: a European cup's first round: Insert draws it again.
    First { kind: u8 },
    /// `1B31(kind, 1)`: a cup's rounds: Insert draws it again.
    Rounds { page: u8 },
    /// `487C(1)`: the group tables: Insert draws them again.
    Tables,
    /// `1B31(kind, 1)` with `DS:02D6` set: a cup's round just drawn: Insert draws it again.
    Drawn { page: u8 },
    /// `3EE3(week, 1)`: the league week's results of a division (1 to 5): Insert draws them again.
    Results { week: u8, league: u8 },
    /// `4743(0)`: the division's table, one look: Insert draws it again.
    Table { league: u8 },
}

impl Drawn {
    /// Whether `key` leaves the screen.
    pub fn ends(self, insert: bool) -> bool {
        matches!(self, Drawn::Round { .. }) || !insert
    }
}

/// [confirmed: F475 item 4, `01EF:4ACD`] the screens of a week of class 3 (League Cup), 4 (FA Cup) or 5 (European cups),
/// in the order shown. `group_week` is `1B55:1798`'s answer.
pub fn week_screens(week: u8, class: u8, group_week: bool) -> Vec<Drawn> {
    match class {
        3 if week < 14 => vec![Drawn::Round { kind: 3, week }],
        3 => vec![Drawn::Rounds { page: 2 }],
        4 if week < 29 => vec![Drawn::Round { kind: 4, week }],
        4 => vec![Drawn::Rounds { page: 4 }],
        5 if week < 20 => [6, 7, 8].map(|kind| Drawn::First { kind }).to_vec(),
        // the final's week shows the European Cup alone
        5 if week == 0x39 => vec![Drawn::Rounds { page: 10 }],
        5 => {
            let mut shown = vec![Drawn::Rounds { page: 10 }];
            if group_week {
                shown.push(Drawn::Tables);
            }
            if week <= 0x30 {
                shown.push(Drawn::Rounds { page: 8 });
            }
            shown.push(Drawn::Rounds { page: 6 });
            shown
        }
        _ => Vec::new(),
    }
}

/// [confirmed: F475 item 4, `01EF:4ACD`] the screens of a league week, over the game as the week handler saw it: for each
/// human manager with a club the division's results and then its table, the first manager always and another only when
/// the two managers' clubs are in different divisions.
pub fn league_screens(week: u8, world: &World) -> Vec<Drawn> {
    let image = world.save_bytes();
    let managers = usize::from(image[Region::State.offset() + 3]);
    let club = |k: usize| image[Region::HumanClubs.offset() + k - 1];
    let level =
        |club: u8| image[Region::Clubs62.offset() + 62 * (usize::from(club.max(1)) - 1) + 0x37];
    let apart = level(club(1)) != level(club(2));
    (1..=managers.min(2))
        .filter(|&k| club(k) != 0 && (k == 1 || apart))
        .flat_map(|k| {
            let league = level(club(k)) + 1;
            [Drawn::Results { week, league }, Drawn::Table { league }]
        })
        .collect()
}

/// [confirmed: F186 item 1, F198 item 2, F475] the pages of the rounds drawn in a week, by the cups' kinds.
pub fn drawn_screens(kinds: &[u8]) -> Vec<Drawn> {
    kinds
        .iter()
        .filter_map(|kind| {
            let page = match kind {
                3 => 2,
                4 => 4,
                6 => 10,
                7 => 8,
                8 => 6,
                _ => return None,
            };
            Some(Drawn::Drawn { page })
        })
        .collect()
}

/// The screen `shown` as the week draws it over the game `world` (as it stood then): rows 1 to 24 and the prompt's row 25
/// (`DS:4EF4`, or `DS:4EDA` under the group tables).
pub fn draw_screen(exe: &Exe, world: &World, shown: Drawn) -> Option<Page> {
    let (mut screen, prompt) = match shown {
        Drawn::Round { kind, week } => (
            ties_page(
                exe,
                world,
                &First {
                    kind,
                    week,
                    second: None,
                },
            )?,
            0x4EF4,
        ),
        Drawn::First { kind } => (
            ties_page(
                exe,
                world,
                &First {
                    kind,
                    week: 10,
                    second: Some(12),
                },
            )?,
            0x4EF4,
        ),
        // [confirmed: F258 item 1] `DS:4EAE` only while `DS:02D6` is set, which `4ACD` leaves clear
        Drawn::Rounds { page } => (rounds_page(exe, world, page, true)?, 0x4EF4),
        Drawn::Tables => (tables_page(exe, world)?, 0x4EDA),
        // [confirmed: F258 item 1, F644 §4] `DS:4EAE` while `DS:02D6` is set
        Drawn::Drawn { page } => (rounds_page(exe, world, page, true)?, 0x4EAE),
        // [confirmed: F219 item 3, F642] both wait with `press any key`
        Drawn::Results { week, league } => (
            crate::original_screen::league_results(exe, world, week, league)?,
            0x4EDA,
        ),
        Drawn::Table { league } => (
            crate::original_screen::league_table(exe, world, league)?,
            0x4EDA,
        ),
    };
    let mut row = Page::default();
    row.stored(exe, prompt)?;
    for column in 1..=80 {
        let (code, attribute) = row.at(25, column);
        screen.print(25, column, &[code], attribute);
    }
    Some(screen)
}
