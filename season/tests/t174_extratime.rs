//! T174: the extra time's starts `7E73` and `7EBE` (F276 item 1).
use onenil_campaign::exe::Exe;
use onenil_campaign::world::{League, SAVE_SIZE};
use onenil_season::machine::Machine;
use onenil_season::week::fulltime::extra_start;

use std::sync::Arc;

fn machine() -> Machine {
    let mut save = vec![0u8; SAVE_SIZE];
    save[1..3].copy_from_slice(&1995u16.to_le_bytes());
    let n = 40usize;
    let mut data = vec![0u8; 16_299 + n + 1 + 7_844 + 3_921 * 2 + 176 * 2 + 528 + 3_920 * 2];
    data[..3].copy_from_slice(&save[..3]);
    data[4..6].copy_from_slice(&(n as u16).to_le_bytes());
    Machine::load(
        Arc::new(Exe::synthetic(&[])),
        League::new(data).unwrap(),
        save,
    )
    .unwrap()
}

/// The first start sets the extra time's clock and posts its event; each takes its side's kick-off record.
#[test]
fn extra_times_starts_set_the_clock_and_the_kick_off_record() {
    let mut m = machine();
    let mut ds = m.ds_image();
    ds[0xD6E4..0xD6E8].copy_from_slice(&[3, 0, 9, 0]);
    ds[0x0D56] = 11;
    ds[0x0D57] = 0;
    ds[0x0380..0x0382].fill(0);
    let mut rng = onenil_season::guest_rng();
    for (first, record) in [(true, 21u8), (false, 10)] {
        extra_start(
            &mut m.world,
            &mut ds,
            &mut rng,
            first,
            |_, _| panic!("no human side: no team screen"),
            |_, _, _| Ok(()),
        )
        .unwrap();
        assert_eq!((ds[0xD09F], ds[0xD0BA]), (record, 1));
    }
    let word = |at: usize| u16::from_le_bytes([ds[at], ds[at + 1]]);
    assert_eq!(
        (word(0xD0AE), word(0xD0B2), ds[0xD0AC], ds[0xA530]),
        (0x1F, 0x59, 0x0F, 0x3E)
    );
}
