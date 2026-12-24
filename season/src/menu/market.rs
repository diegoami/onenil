//! [designed: T257] Row 5, the transfer market's list. [confirmed: F292 the screen `01EF:0EA4`, F286 the list
//! `01EF:0572`, its offer of a squad `04A4` and its sort `03BD`] A screen shows [`list`] of [`kind`], Left and Right
//! turning the kind over, and takes the chosen player to [`super::bid`].
use super::turn;
use onenil_campaign::guest::{GuestWorld, Region};

const CLUB: usize = 62;
/// [confirmed: F286 item 1] the list holds at most 400 players.
const LIST: usize = 400;

fn level(world: &GuestWorld, club: u8) -> u8 {
    world.u8(Region::Clubs62, CLUB * (usize::from(club) - 1) + 0x37)
}

/// [confirmed: F292 item 1] the half of the market the screen opens on: 1 for a manager at a club of level 1 to 4.
/// `None` without a club.
pub fn kind(world: &GuestWorld) -> Option<u8> {
    let (_, club) = turn(world)?;
    Some(u8::from((1..=4).contains(&level(world, club))))
}

/// [confirmed: F286 item 2] the original's quicksort by the position byte `p8+7`, which does not keep the order of equals.
fn sort(world: &GuestWorld, list: &mut [u16], lo: usize, hi: usize) {
    let key = |id: u16| world.u8(Region::Players8, 8 * usize::from(id) + 7);
    let pivot = key(list[(lo + hi) >> 1]);
    let (mut i, mut j) = (lo as isize, hi as isize);
    loop {
        while key(list[i as usize]) < pivot {
            i += 1;
        }
        while key(list[j as usize]) > pivot {
            j -= 1;
        }
        if i <= j {
            list.swap(i as usize, j as usize);
            i += 1;
            j -= 1;
        }
        if i > j {
            break;
        }
    }
    if (lo as isize) < j {
        sort(world, list, lo, j as usize);
    }
    if i < hi as isize {
        sort(world, list, i as usize, hi);
    }
}

/// [confirmed: F286 items 3 and 4] the players offered by the clubs of the half `kind` (level 1 to 5, or the others):
/// those of 18 or more who are marked for sale or have no weeks left, the human managers' own lists with them.
pub fn list(world: &GuestWorld, kind: u8) -> Vec<u16> {
    let mut list = vec![];
    let Some((_, own)) = turn(world) else {
        return list;
    };
    let offer = |list: &mut Vec<u16>, words: &dyn Fn(usize) -> u16| {
        for k in 0..20 {
            let id = words(k);
            let p = usize::from(id);
            if id == 0
                || world.u8(Region::Players8, 8 * p) == own
                || world.u8(Region::Players8, 8 * p + 1) <= 0x11
            {
                continue;
            }
            if (world.u8(Region::Players15, 15 * p + 0xD) == 2
                || world.u8(Region::Players15, 15 * p + 0xC) == 0)
                && list.len() < LIST
            {
                list.push(id);
            }
        }
    };
    for place in 0..176 {
        let club = world.u8(Region::TableOrder, place);
        if club == 0 || u8::from((1..=5).contains(&level(world, club))) != kind {
            continue;
        }
        let base = CLUB * (usize::from(club) - 1);
        offer(&mut list, &|k| world.u16(Region::Clubs62, base + 2 * k));
        if let Some(m) = (1..=2).find(|&m| world.u8(Region::HumanClubs, m - 1) == club) {
            offer(&mut list, &|k| {
                world.u16(Region::State, 0x30 + 0x28 * m + 2 * k)
            });
        }
    }
    if list.len() > 1 {
        let last = list.len() - 1;
        sort(world, &mut list, 0, last);
    }
    list
}
