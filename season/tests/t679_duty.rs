//! [confirmed: archaeology F674, `runs/T679/duty-*.json` at `3ed2461c`] International duty from the call-up to the
//! return: the original's runs, week by week (draws and image) and its menu steps (draws and changed bytes). The values
//! were given to archaeology before its records were read. Skipped without the originals and their start images.
use onenil_campaign::exe::Exe;
use onenil_campaign::guest::{GuestWorld, Region};
use onenil_campaign::world::League;
use onenil_season::ask::{self, Question, Reply};
use onenil_season::machine::Machine;
use onenil_season::menu::{player, squad, youth};
use onenil_season::week::finance::WageTables;
use onenil_season::week::menu;
use onenil_season::{guest_rng, GameRng, Inputs, Unported};
use sha2::Digest;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Clone, Copy)]
enum Action {
    Look,
    /// Return on a place, then on another.
    Exchange(usize, usize),
    /// `F` on the player in the row, both questions answered yes.
    Release(usize),
    /// `S`.
    Sell(usize),
    /// `N`, one confirmation of the offer as it stands; `true` flips the international clause first.
    Contract(usize, bool),
    /// `H`: a goalkeeper on trial for the period.
    Hire(u8),
}

enum Step {
    /// A week: its draws and the image's digest.
    Week(usize, &'static str),
    /// The week the original stops in too, at a screen that waits for the human.
    Stops,
    /// A menu step: its draws, the bytes changed outside the names, their `offset,before,after;` digest, and the spans
    /// of the names it wrote.
    Visit(
        Action,
        usize,
        usize,
        &'static str,
        &'static [(usize, usize)],
    ),
    /// The declared changes: a bit of a player's `+0xB`, the same for the last player of the manager's own list, a byte
    /// of the two player records, a byte of the week's calendar entry of the club and its opponent, the club's place in
    /// the order, a player moved to another club.
    Bit(usize, u8, bool),
    BitOwn(u8, bool),
    P8(usize, usize, u8),
    P15(usize, usize, u8),
    Calendar(usize, usize, u8),
    Place(usize),
    Move(u16),
}

struct Case {
    name: &'static str,
    start: &'static str,
    steps: &'static [Step],
}

/// The start images, by the path under `.cache` and the first digits of their sha256.
const STARTS: [(&str, &str, &str); 5] = [
    (
        "week17",
        "oracle/d230502014be7624/week-01-17.1-0",
        "20492a0d",
    ),
    ("week5", "saves/league-one-verified/SAVE1.1-0", "d17a7abb"),
    (
        "week23",
        "oracle/c43fd8ffc31a17e5/week-04-23.1-0",
        "430398f0",
    ),
    (
        "week54",
        "oracle/d8354f5b70de5b7a/week-01-54.1-0",
        "b5914eaa",
    ),
    (
        "offer-week13",
        "oracle/T166/abad4b6945c6c9b6/week-04-13.1-0",
        "4a98e384",
    ),
];

#[rustfmt::skip]
const CASES: &[Case] = &[
    Case { name: "natural", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Week(21276, "f485d86ae1e81b8328cf5ca6c0e2b57395b9342a89174b388efaf6fed7f849b6"), Step::Week(18963, "40224eae1e0b1b45ec77864a1a134a6732b3775ff05fb54de955bf76ef5dd149"), Step::Week(21367, "4a05cef6585484cf0d77013df3e09d508a33dff97a3e91460dfdf55ccf984852"), Step::Week(11607, "eb93bd0406097388ed1901d4987355e8116f4dced5468982259bf0aff1aff16e"), Step::Week(13436, "f964d15770193d456ded829009145f0dea60ba8495d9eee420da792e8c97a41c"), Step::Week(21192, "6b3a56fb0f0e4ecc8f52e78b554f056be1835c106e1885600f45b45edd08db83"), Step::Week(16182, "a14a8411eab9a272fecbc0a7f8fc5cc31af6137f914fef6f9d30e3ff040368a8"), Step::Week(20613, "792166fbede5e66bd823b113b5cccc8a3699a38b295f0327e6af8bf6a2c0b580"), Step::Week(2843, "b4f049ee0e2a320df7d3d4cd2a7e84443f6ee7e8f3a43f36e5da56bdbd4c0614"), Step::Week(21206, "c3595a7475f0eef9c0f600f5cdf1db620a6069a3a0a408166cbcfcd5d9a9ee76"), Step::Week(16614, "0344f7a2ef65805d904ccd7b37dabd3c6bb66339f316ef08ce2ff42df525c574"), Step::Week(21109, "5f13e2fc64eab0532728c053c775edaddc820b8d68e51fe405916f8281f839bb")] },
    Case { name: "clause-off-both", start: "week17", steps: &[Step::Bit(2583, 1, false), Step::Bit(2585, 1, false), Step::Week(16540, "7213f1049edeaf1b0a635e58c3281951b2fa13892f075cd62aa63c5650d55a8c")] },
    Case { name: "suspended", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Bit(2583, 8, true), Step::Week(21276, "f485d86ae1e81b8328cf5ca6c0e2b57395b9342a89174b388efaf6fed7f849b6")] },
    Case { name: "injured", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::P15(2583, 8, 0), Step::Week(21442, "b346c1026159c26a44681aa65609089d0b8ab9939e2a95b4b22b87d71b0a5652")] },
    Case { name: "moved", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Move(2585), Step::Week(21995, "819ac1a81c89c41a504524e590be8ccd56df9a1edbf4f35471735089873301c0")] },
    Case { name: "friendly", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Calendar(19, 0, 1), Step::Week(20938, "b9330f0bce6b9bd9d12da355944588af2f7fc54760cfbdb70c9fa6f77a573e3f")] },
    Case { name: "no-match", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Calendar(19, 1, 0), Step::Week(15098, "9db4beb12c33932ba5058ae70eae81bd96b512a529efe4a42b7ceb1bb270fd8e"), Step::Week(18745, "d44f1df25ac668fee3d264469a0ab956000a38bd8e1c22e321c6ff6e72a83899")] },
    Case { name: "no-match-place-100", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Calendar(19, 1, 0), Step::Place(100), Step::Week(15098, "0c076962b47d19e35a60e64cf9f07938e7394e183e65ea91a93b8299fc4c8305"), Step::Week(18959, "d81652826e7e63f33c1df6d6963a6eb99f3e09047aa581e55c1928fad14bfce5")] },
    Case { name: "rating-duty", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::P8(2585, 4, 200), Step::Week(21276, "1dc2c7066463428ce9cdebd2fa6e0039768a18df6222599f79bd490a21ebf9a6")] },
    Case { name: "rating-free", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::P8(2585, 4, 200), Step::Bit(2585, 2, false), Step::Week(21442, "9f37f456c13b8be7c93058c4baadcadacd089969d05ca89d57df1c4c074c8eaa")] },
    Case { name: "twice", start: "week17", steps: &[Step::Bit(2583, 2, true), Step::Week(16418, "7812a12468163228857d232396aab68fe9df3da216b348604c6d7ff5fff805c9")] },
    Case { name: "twice-week6", start: "week5", steps: &[Step::Bit(2583, 2, true), Step::P8(2583, 4, 255), Step::Calendar(6, 1, 0), Step::Week(15463, "49e6758afac91a74bb1d576da526fe9920948a4821bc3efc2e4284272f5ef57c")] },
    Case { name: "twice-week24", start: "week23", steps: &[Step::Bit(2583, 2, true), Step::P8(2583, 4, 255), Step::Calendar(24, 1, 0), Step::Week(15167, "670e79a8400eb62a008ff9336d702e93e7b82f7a830aa1fe7e5938aa07c7e3f8")] },
    Case { name: "season", start: "week54", steps: &[Step::Week(20760, "03a3be362e5ffc7f4c6aa0a51a1b940789a8511c421aa78d5fb7d8c1a255fdd9"), Step::Week(21904, "f4a1112a53e8a0f221a3f51420df7ebe28b9c4f094b41e0c19e3abf04c3aeb35"), Step::Bit(2583, 2, true), Step::Week(9260, "a18bdf8f618a4358827afa5fa13632c8eb2398cdcd8697bea701c3d585602fad"), Step::Week(10686, "6d0a04acee15b75e211e69347025bda6ab07f63b1fca6e42bf8cdbd4094cfdf0"), Step::Week(22889, "e8754ed773b8e00fd74c2447be0a436bb56bf2bfe0ff5aaae9f771a845e39de4"), Step::Week(23129, "796366d6fcd29c31ec5f27fc81fa04d07d633f7cde42741961056294bb59952b")] },
    Case { name: "abroad", start: "offer-week13", steps: &[Step::Week(15666, "8dd9973e86e58b447b47ccadb92245d516ffe9c95e9a7df73a3438975dbdf7b7"), Step::Week(21430, "b54a4ca7bf255a15d22f79b9c7ba32a900d6c163ed45da7409ef43b5a49e88d7"), Step::Week(21047, "97aa20372645226ba7cecb50b29cd2030b3bc654f41082e079c3fc161c81b54b"), Step::Week(21843, "98d59702ea07129519786ad4755019070698e678426eb9a767c9286acec599a2"), Step::Week(17183, "4daf66ebc1aabf73d0283d50de82bf74f17ab1646081bea2db749ba6af438a0c"), Step::Week(21402, "496723a3174a2c8901fc430c1482c8e8c6e2e411a990efcc553f8d82c5b049d8"), Step::Stops] },
    Case { name: "clause-yes", start: "week17", steps: &[Step::Visit(Action::Contract(13, false), 4, 3, "5b46e9d8bd597174b64ebbb0823ec2c46ff42bae63f9471b2386a110b05973ac", &[]), Step::Week(16540, "cb5f5e0cc808d0bc1bf809733f8fadef1dc3bed40541fe76d6b9cd03ee2d2a15"), Step::Week(21276, "e13507f201cd58cd13e90fd5227aee1d009685a9b7244a6da0fc9d91f43ca126")] },
    Case { name: "clause-no", start: "week17", steps: &[Step::Visit(Action::Contract(13, true), 4, 4, "5a148d0685a8d189884b2dac3a377fb11401b29c13f604cf6cb7d51aa0e8e829", &[]), Step::Week(16540, "5ff92be8f5bb1f30fb65b89d19921f2b5247f982f80161d6d4c534093520afff"), Step::Week(21442, "a8fa27c9a2c9175817f8528759cfe7455e2dc5de985b7c6b951f875eccfab0d0")] },
    Case { name: "look", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Visit(Action::Look, 0, 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", &[]), Step::Visit(Action::Look, 0, 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", &[])] },
    Case { name: "look-cleared", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Bit(2583, 2, false), Step::Bit(2585, 2, false), Step::Visit(Action::Look, 0, 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", &[])] },
    Case { name: "into-eleven", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Visit(Action::Exchange(13, 11), 0, 8, "b71e8e580ae22627d23dcec0c8b4cc8cd22cbe1ae82ce734dbedd25cd849645f", &[]), Step::Week(21276, "f485d86ae1e81b8328cf5ca6c0e2b57395b9342a89174b388efaf6fed7f849b6")] },
    Case { name: "release", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Visit(Action::Release(13), 0, 28, "1f9248c25e5a7074476deeaba69b8c966899333bb36ab247b881e2770ee20c79", &[(152329, 1)]), Step::Week(21934, "98fa50f55a388f895717f2fb6a18ead637960e6443318b252ca6198ce6409b07"), Step::Week(18802, "03545dfdfa3269f123883f7e098b6e8b851a952be944899fd93ca5d88cbe077b")] },
    Case { name: "list", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Visit(Action::Sell(13), 0, 1, "b7c2870dd637cee05b1bea3445914213de39621155cb416eff2508a5b940d448", &[]), Step::Week(21276, "f84e1e199a5feb9a05f7299edf4931be04ff9871a75854e44d61f17e20b8860a")] },
    Case { name: "contract-flagged", start: "week17", steps: &[Step::Week(16540, "73f5da7f716067fdf626a1d956c5ee6a42fa52601566890b99b6135ae3756aea"), Step::Visit(Action::Contract(13, false), 4, 3, "6cdf765bf11f1203fb5feb8b260803f1021e03ac4abd6ed716a42d4c2ec219d3", &[]), Step::Week(21276, "0394501a926fe1cb920accf21438dbc6cd1d0e0382b3a15340f385e2a5ddfafe")] },
    Case { name: "own-match", start: "week17", steps: &[Step::Visit(Action::Hire(1), 11, 17, "704d7d2d6bb4adedec16079d405db4308a9e9e808a2355a2bdbd06fc8edb84a8", &[(175236, 1)]), Step::BitOwn(2, true), Step::Week(16540, "93bdb42ce4566cbace6bd753e242ea183b4a98d806c784b2ee00abf98c5aaa13")] },
    Case { name: "own4-match", start: "week17", steps: &[Step::Visit(Action::Hire(4), 11, 17, "eb79a055de414b343910dfaf73620e535d1be8475421009334fb5677376e6331", &[(175236, 1)]), Step::BitOwn(2, true), Step::Week(16540, "6632cbe69d412146ceed09cfcda82ceb533bfea2abd7afecae2ae1362ece97dc")] },
];

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", sha2::Sha256::digest(bytes))
}

fn originals() -> Option<PathBuf> {
    std::env::var_os("ONENIL_ORIGINALS")
        .map(PathBuf::from)
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.cache")))
        .filter(|p| {
            p.join("One-Nil96/1-0.EXE").is_file() && STARTS.iter().all(|s| p.join(s.1).is_file())
        })
}

fn squad_word(w: &GuestWorld, club: usize, k: usize) -> u16 {
    w.u16(Region::Clubs62, 62 * (club - 1) + 2 * k)
}

fn set_bit(w: &mut GuestWorld, id: usize, bit: u8, on: bool) {
    let before = w.u8(Region::Players15, 15 * id + 11);
    let mask = 1u8 << (bit - 1);
    let after = if on { before | mask } else { before & !mask };
    w.set_u8(Region::Players15, 15 * id + 11, after);
}

fn declare(w: &mut GuestWorld, step: &Step) {
    let club = usize::from(w.u8(Region::HumanClubs, 0));
    match *step {
        Step::Bit(id, bit, on) => set_bit(w, id, bit, on),
        Step::BitOwn(bit, on) => {
            let own = (0..20).map(|k| usize::from(w.u16(Region::State, 0x58 + 2 * k)));
            let last = own.filter(|&id| id != 0).last().unwrap();
            set_bit(w, last, bit, on);
        }
        Step::P8(id, at, v) => w.set_u8(Region::Players8, 8 * id + at, v),
        Step::P15(id, at, v) => w.set_u8(Region::Players15, 15 * id + at, v),
        Step::Calendar(week, at, v) => {
            let entry = |c: usize| 174 * (c - 1) + 3 * (week - 1);
            let other = usize::from(w.u8(Region::Clubs174, entry(club) + 1));
            for c in [club, other].into_iter().filter(|&c| c != 0) {
                w.set_u8(Region::Clubs174, entry(c) + at, v);
            }
        }
        Step::Place(there) => {
            let here = (0..176)
                .find(|&i| usize::from(w.u8(Region::TableOrder, i)) == club)
                .unwrap();
            let other = w.u8(Region::TableOrder, there - 1);
            w.set_u8(Region::TableOrder, there - 1, club as u8);
            w.set_u8(Region::TableOrder, here, other);
        }
        Step::Move(id) => {
            let other = (1..=176)
                .find(|&c| c != club && (11..20).any(|k| squad_word(w, c, k) == 0))
                .unwrap();
            let free = (11..20).find(|&k| squad_word(w, other, k) == 0).unwrap();
            let at = (0..20).find(|&k| squad_word(w, club, k) == id).unwrap();
            w.set_u16(Region::Clubs62, 62 * (club - 1) + 2 * at, 0);
            w.set_u16(Region::Clubs62, 62 * (other - 1) + 2 * free, id);
        }
        Step::Week(..) | Step::Stops | Step::Visit(..) => unreachable!(),
    }
}

fn act(w: &mut GuestWorld, rng: &mut GameRng, action: Action) {
    squad::enter(w).unwrap();
    match action {
        Action::Look => {}
        Action::Exchange(a, b) => assert!(player::exchange(w, a, b).unwrap()),
        Action::Release(row) => {
            let t = WageTables::from_world(w).unwrap();
            let done = squad::release(w, &t, row);
            assert!(matches!(done, squad::Release::Released(_)), "{done:?}");
        }
        Action::Sell(row) => assert_eq!(player::sell(w, row), player::Sell::Listed),
        Action::Contract(row, flip) => {
            let t = WageTables::from_world(w).unwrap();
            let mut asked = 0;
            let got = player::contract(w, rng, &t, row, &mut |offer| {
                asked += 1;
                let mut answer = offer.clone();
                answer.clause ^= flip;
                (asked == 1).then_some(answer)
            });
            assert_eq!(got.unwrap(), player::Contract::Signed);
        }
        Action::Hire(period) => {
            let t = youth::Tables::from_world(w).unwrap();
            let got = youth::hire(w, rng, &t, 0, period).unwrap();
            assert!(matches!(got, youth::Youth::Hired(_)), "{got:?}");
        }
    }
    squad::leave(w).unwrap();
}

fn run(root: &Path, exe: &Arc<Exe>, case: &Case) {
    let start = STARTS.iter().find(|s| s.0 == case.start).unwrap();
    let save = std::fs::read(root.join(start.1)).unwrap();
    assert!(digest(&save).starts_with(start.2), "{}", start.0);
    let league = League::load(root.join("One-Nil96/ENGL-95.DAT")).unwrap();
    let mut m = Machine::load(exe.clone(), league, save).unwrap();
    m.world.set_u8(Region::State, 0xF2, 0); // Watch match off
    let mut rng = guest_rng();
    rng.attach_trace();
    // the job offer of the start at a club that will move abroad is taken, once
    let mut take_job = case.start == "offer-week13";
    for (n, step) in case.steps.iter().enumerate() {
        let at = format!("{} step {}", case.name, n + 1);
        match *step {
            Step::Week(draws, image) => {
                let take = take_job;
                let asked_job = Arc::new(std::sync::atomic::AtomicBool::new(false));
                let flag = asked_job.clone();
                ask::with(
                    move |q: &Question, _: &GuestWorld| match q {
                        Question::Job { .. } if take => {
                            flag.store(true, std::sync::atomic::Ordering::SeqCst);
                            Reply::Key(b'y')
                        }
                        _ => q.headless(),
                    },
                    || m.advance(&mut rng, &Inputs::default()),
                )
                .unwrap();
                take_job &= !asked_job.load(std::sync::atomic::Ordering::SeqCst);
                menu::return_to_menu(&mut m.world);
                assert_eq!(rng.take_trace().unwrap().len(), draws, "{at}");
                rng.attach_trace();
                assert_eq!(digest(&m.world.to_save_bytes()), image, "{at}");
            }
            Step::Stops => {
                let got = m.advance(&mut rng, &Inputs::default());
                let stop = Unported("0AB9:D29E (a refused line-up asks the player)");
                assert_eq!(got.err(), Some(stop), "{at}");
            }
            Step::Visit(action, draws, changed, pin, names) => {
                let before = m.world.to_save_bytes();
                act(&mut m.world, &mut rng, action);
                assert_eq!(rng.take_trace().unwrap().len(), draws, "{at}");
                rng.attach_trace();
                menu::return_to_menu(&mut m.world);
                let now = m.world.to_save_bytes();
                let rows: Vec<String> = (0..now.len())
                    .filter(|&i| now[i] != before[i])
                    .filter(|&i| !names.iter().any(|&(o, len)| (o..o + len).contains(&i)))
                    .map(|i| format!("{i},{},{};", before[i], now[i]))
                    .collect();
                assert_eq!(rows.len(), changed, "{at}");
                assert_eq!(digest(rows.concat().as_bytes()), pin, "{at}");
            }
            ref declared => declare(&mut m.world, declared),
        }
    }
}

#[test]
fn every_duty_run_the_records_hold() {
    let Some(root) = originals() else {
        eprintln!("skipped: no originals or start images");
        return;
    };
    let exe = Arc::new(Exe::load(root.join("One-Nil96/1-0.EXE")).unwrap());
    assert_eq!(CASES.len(), 25);
    std::thread::scope(|scope| {
        for cases in CASES.chunks(7) {
            let (root, exe) = (&root, &exe);
            scope.spawn(move || cases.iter().for_each(|case| run(root, exe, case)));
        }
    });
}
