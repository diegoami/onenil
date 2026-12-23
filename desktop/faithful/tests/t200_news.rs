//! T200: the week's transfer news (`06E8:346F`, archaeology F220). The shipped game's first four weeks give the pages the
//! original showed, captured by archaeology (`runs/T49/session-r0002/step-0014.json` week 1; `runs/T54/session-r0001/`
//! steps 0021, 0028, 0035 weeks 2 to 4): rows 1 to 15, by digest.
use onenil_campaign::{
    exe::Exe,
    guest::Region,
    world::{League, World},
};
use onenil_desktop::original_screen::{character, transfer_news};
use onenil_season::{guest_rng, machine::Machine, Inputs};
use sha2::{Digest, Sha256};

#[test]
fn the_first_four_weeks_news_are_the_originals_pages() {
    let Some(path) = Exe::find_cached() else {
        eprintln!("skipped: no 1-0.EXE");
        return;
    };
    let folder = path.parent().unwrap();
    let save = std::fs::read(folder.join("SAVE1.1-0")).unwrap();
    let league = League::load(folder.join("ENGL-95.DAT")).unwrap();
    let exe = std::sync::Arc::new(Exe::load(&path).unwrap());
    let mut machine = Machine::load(exe.clone(), league.clone(), save).unwrap();
    machine.world.set_u8(Region::State, 0xF2, 0);
    let mut rng = guest_rng();
    for (week, digest) in [
        "c508720e522e1acd0dbbe255f7e31c5fd0517295defdd1caf14e9f6060ffa623",
        "ad4849ba8131a55a993eceacf9ad7208abf5b3e652205c0e932e0a6619c79e32",
        "b1e544eef47aa1ee7ccef21fd59bbb33ed3a89dd482f354de3a621cb14b2edf4",
        "061e2d8581d7a49dff73974137f132ad794a06b3f0bed542362870a239deda92",
    ]
    .into_iter()
    .enumerate()
    {
        let report = machine.advance(&mut rng, &Inputs::default()).unwrap();
        onenil_season::week::menu::return_to_menu(&mut machine.world);
        let world = World::new(machine.world.to_save_bytes(), league.clone()).unwrap();
        let page = transfer_news(&exe, &world, &report.news).unwrap();
        let text = (1..=15)
            .map(|row| {
                let line: String = (1..=80)
                    .map(|column| match page.at(row, column).0 {
                        0 => ' ',
                        code => character(code),
                    })
                    .collect();
                line.trim_end().to_string()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            format!("{:x}", Sha256::digest(text.as_bytes())),
            digest,
            "week {}:\n{text}",
            week + 1
        );
    }
}
