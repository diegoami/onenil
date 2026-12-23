//! [confirmed: archaeology F644, F257, F216] The cup screens' first pages (`06E8:14E6`, `15E2`, `1615`), rows 1 to 24: the
//! title and the week's home ties of one cup in the table's order, two-leg ties with their leg line. Row 25 is the
//! frame's and is not drawn here.
use crate::original_screen::{entry, fields, goals_at, result, score, whole_league, Page};
use onenil_campaign::{exe::Exe, world::World};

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

/// The first page `page` (1, 3, 5, 7 or 9) as the world's calendar holds it.
pub fn first_page(exe: &Exe, world: &World, page: u8) -> Option<Page> {
    let cup = first(page)?;
    if !whole_league(world) {
        return None;
    }
    let mut screen = Page::default();
    // [confirmed: F257 item 1] rows 1 to 24 are filled blank before anything is printed
    for row in 1..=24 {
        screen.print(row, 1, &[b' '; 80], 0);
    }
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
        tie(&mut screen, exe, world, &cup, row, column, (club, opponent))?;
        if cup.second.is_some() {
            row += 1;
        }
    }
    Some(screen)
}

fn kind_of(world: &World, club: u8, week: u8) -> u8 {
    let at = 174 * (usize::from(club) - 1) + 3 * (usize::from(week) - 1);
    world.save_bytes()[onenil_campaign::guest::Region::Clubs174.range()][at]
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
fn title(exe: &Exe, kind: u8, week: u8) -> Option<Vec<u8>> {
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
