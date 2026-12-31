//! [confirmed] Original presentation boundaries,static d9e20a4.
//! Numeric queue/counter effects remain in compiled0F94/0E45/0F42.
//! Sound countdown/ISR phase ownership:main amendment8fdce1d and
//! records/T37/presentation-clock-boundary-r0001.json.
use super::compiled::Cpu;
use super::native::{At, Key, Poll};
pub(super) fn commentary_display(c: &mut Cpu) -> Result<(), String> {
    c.ret(false, 6)
}
fn sound_request(c: &mut Cpu, burst: bool) -> Result<(), String> {
    c.enter(if burst { 6 } else { 0 })?;
    let (offset, segment) = c.far(c.r[11], 0xD7D2)?;
    if c.read(segment, offset.wrapping_add(2), 8)? != 0 {
        let duration = c.read(c.r[10], c.r[5].wrapping_add(6), 16)?;
        let ticks = if burst {
            duration.wrapping_mul(c.read(c.r[11], 0xD5C, 16)?)
        } else {
            duration
        };
        c.presentation.push(serde_json::json!({"site":if burst{"1998:01E0"}else{"1998:00D6"},"kind":if burst{"tone_burst"}else{"delay"},"ticks":ticks}));
    }
    c.r[4] = c.r[5];
    c.r[5] = c.pop()?;
    c.ret(true, 2)
}
/// [derived: listing `24BC:19A6`-`19EA`] The delay: it waits until a key or until the tick counter has passed
/// `18 * DS:E0DA * n` ticks, writing only its own locals: with no key, time passes and no draw or state but the clock
/// changes. [designed] The season machine has neither key nor clock, so on its path the call returns at once.
pub(super) fn delay_wait(c: &mut Cpu) -> Result<(), String> {
    // [confirmed: F640, `0AB9:B984`–`B994`] B6BD's delay ends at a key or, without a key, keeps the incumbent.
    // A buffered key is already available to the guest's following `0C58` and `099B`.
    if c.call_chain().last() == Some(&(0x0AB9, 0xB98B)) {
        let ds = c.r[11];
        c.write(ds, 0xDE89, 8, 0)?;
        if c.read(ds, 0xDE8E, 16)? == 0 {
            if let Some(key) = poll(c, At::Selection)? {
                c.write(ds, 0xDE90, 16, key.code())?;
                c.write(ds, 0xDE8E, 16, 1)?;
                c.reset_root_budget();
            }
        }
        return c.ret(true, 2);
    }
    // [confirmed: F636 §1, F637, the listing `6AF9`-`6B0E`] the offered substitution's notice: a key that comes while it
    // waits is left in the program's queue (`DS:DE8E`, `DE90`) for the poll that follows; [designed] the source is asked
    // once, as the wait starts
    if c.call_chain().last() == Some(&(0x0AB9, 0x6AFE)) {
        if let Some(key) = poll(c, At::Notice)? {
            let ds = c.r[11];
            c.write(ds, 0xDE90, 16, key.code())?;
            c.write(ds, 0xDE8E, 16, 1)?;
        }
    }
    c.ret(true, 2)
}
/// [designed: owner, 2026-12-25, O16] The game takes a mouse to be present, as in every run of the original it is
/// compared with.
const MOUSE_PRESENT: bool = true;

/// `1998:00D6`, the delay. [confirmed: archaeology T709, the writer of the word `2BC6`'s way A reads] With the delay byte
/// `[DS:D7D2]+2` above 0 it polls the mouse (`0AB9:0C58` .. `24BC:098F` .. `0259`), and `0259`'s `ENTER` leaves `098F`'s
/// `BP` on the stack. `1AE2` later reads that word unset, so this one word of the poll is written here, where the poll
/// stands; at delay 0 there is no poll and whatever was there before shows through.
pub(super) fn sound_delay(c: &mut Cpu) -> Result<(), String> {
    let (offset, segment) = c.far(c.r[11], 0xD7D2)?;
    if MOUSE_PRESENT && c.read(segment, offset.wrapping_add(2), 8)? != 0 {
        // against `SP` as this routine is entered: the slot and the `BP` saved in it
        let (sp, ss) = (c.r[4], c.r[10]);
        c.write(ss, sp.wrapping_sub(0x36), 16, sp.wrapping_sub(0x14))?;
    }
    sound_request(c, false)
}
pub(super) fn sound_burst(c: &mut Cpu) -> Result<(), String> {
    sound_request(c, true)
}

// [confirmed] Original78B7 no-key path791B→79D5,DB68 guards (static d9e20a4).
// [designed] TickSession explicitly admits a no-pending-key external input.
// Status text lives outside the declared gameplay pitch;mode writes remain native.
pub(super) fn neutral_watch_input(c: &mut Cpu) -> Result<(), String> {
    let ds = c.r[11];
    let (o, s) = c.far(ds, 0xD7D2)?;
    let speed = c.read(s, o.wrapping_add(2), 8)?;
    c.presentation
        .push(serde_json::json!({"site":"0AB9:78B7","kind":"speed_status","speed":speed}));
    // [confirmed: F447, F634 §1, `7916`] the poll: a waiting key is read and acted on, else `DB68` when it is pending
    if let Some(key) = poll(c, At::Play)? {
        act(c, key)?;
    } else if c.read(ds, 0xD1CC, 8)? != 0 {
        stop_watching(c)?;
    }
    if c.read(ds, 0xD074, 8)? != 0 {
        // [designed: T252] unwatched after `R` there is no tick to start the step limit again: each turn's poll does
        if c.inner_sites {
            c.reset_root_budget();
        }
        c.presentation
            .push(serde_json::json!({"site":"0AB9:79E6","kind":"speaker_off"}));
    }
    c.ret(false, 0)
}

/// [designed: T704] The human side's places, read without changing anything.
fn squad(c: &mut Cpu) -> Result<Vec<super::native::SquadPlace>, String> {
    let ds = c.r[11];
    let club = u16::from(c.peek(ds, 0xDCBA, 8)? as u8);
    let (clubs, clubs_at) = c.far(ds, 0xD7C2)?;
    let (players, players_at) = c.far(ds, 0xD7BE)?;
    let (rows, rows_at) = c.far(ds, 0xD7BA)?;
    let mut squad = Vec::new();
    for k in 0..20 {
        let place = clubs.wrapping_add(62 * club.wrapping_sub(1) + 2 * k);
        let id = c.peek(clubs_at, place, 16)?;
        let row = players.wrapping_add(15u16.wrapping_mul(id));
        squad.push(super::native::SquadPlace {
            id,
            fitness: c.peek(players_at, row.wrapping_add(8), 8)? as u8,
            status: c.peek(players_at, row.wrapping_add(11), 8)? as u8,
            position: c.peek(rows_at, rows.wrapping_add(8u16.wrapping_mul(id) + 6), 8)? as u8,
        });
    }
    Ok(squad)
}

/// The key the human gives at this poll, if any (no source: none).
fn poll(c: &mut Cpu, at: At) -> Result<Option<Key>, String> {
    let Some(keys) = c.keys.clone() else {
        if at != At::Play {
            if let Some(prompts) = &mut c.debug_prompts {
                let default = match at {
                    At::Notice => "let-notice-expire",
                    At::Selection => "keep-incumbent",
                    At::Order => "next-in-list",
                    At::Interval | At::PreMatch => "continue",
                    At::Result => "leave-result",
                    At::Screen => "unanswered-screen",
                    At::Play => unreachable!(),
                };
                prompts.push(serde_json::json!({"tick": c.watch_tick,
                    "phase": format!("{at:?}"), "default": default}));
            }
        }
        return Ok(None);
    };
    let ds = c.r[11];
    if at == At::Screen {
        if let Ok(squad) = squad(c) {
            super::native::see_squad(squad);
        }
    }
    let poll = Poll {
        tick: c.watch_tick,
        remaining: c.peek(ds, 0xD0AE, 16)?,
        score: [c.peek(ds, 0xD0C4, 8)? as u8, c.peek(ds, 0xD0C5, 8)? as u8],
        at,
        // [confirmed: F499, F636] The word pushed at `6AF5` follows the far return address.
        notice_seconds: if at == At::Notice {
            Some(c.peek(c.r[10], c.r[4].wrapping_add(4), 16)?)
        } else {
            None
        },
    };
    let mut source = keys.lock().map_err(|_| "the key source panicked")?;
    // [designed: T252] what the player is looking at: the pitch's own page under the timed notice, else the page
    // the screens are drawn on
    let page = if at == At::Notice { 0x90000 } else { 0x91000 };
    let cells: &[u8] = match at {
        At::Play => &[],
        _ => &c.e.image[page..page + 4000],
    };
    Ok(source(poll, cells))
}

/// [confirmed: the listing `0AB9:DB68`-`DBC5`; F638 §5] `DB68`, the key `R` and each later poll while `DS:D1CC` is set:
/// nothing once the match is unwatched, at time 0 or with `D0B9` set. With the clock stopped (`D0B8` 0) it says
/// `HANG ON` once and sets `D1CC`; with it running `D074` = `D075` = 1, `D1CC` = 0 and the statistics are drawn.
fn stop_watching(c: &mut Cpu) -> Result<(), String> {
    let ds = c.r[11];
    if c.read(ds, 0xD074, 8)? != 0 || c.read(ds, 0xD0AE, 16)? == 0 || c.read(ds, 0xD0B9, 8)? != 0 {
        return Ok(());
    }
    if c.read(ds, 0xD0B8, 8)? == 0 {
        return c.write(ds, 0xD1CC, 8, 1);
    }
    c.write(ds, 0xD074, 8, 1)?;
    c.write(ds, 0xD075, 8, 1)?;
    c.write(ds, 0xD1CC, 8, 0)?;
    // `1998:045C(1, 0)`: shown only, so only where somebody looks
    if c.keys.is_some() {
        c.push(0)?;
        c.push(1)?;
        c.invoke(
            super::action_graph::p_1998_045c,
            true,
            0x1998,
            0x045C,
            0xDBC4,
        )?;
    }
    Ok(())
}

/// [confirmed: F447 item 3, F634 §2, the listing `793F`-`79CE`] What `78B7` does with a key.
fn act(c: &mut Cpu, key: Key) -> Result<(), String> {
    let ds = c.r[11];
    match key {
        // the list of the match's events (`0B53`): a screen, nothing the match reads
        Key::Space => c
            .presentation
            .push(serde_json::json!({"site":"0AB9:0B53","kind":"event_list"})),
        // the delay's byte `[DS:D7D2]+2`, 0 to 30
        Key::Left | Key::Right => {
            let (o, s) = c.far(ds, 0xD7D2)?;
            let at = o.wrapping_add(2);
            let n = c.read(s, at, 8)?;
            if key == Key::Left && n < 0x1E {
                c.write(s, at, 8, n + 1)?;
            } else if key == Key::Right && n > 0 {
                c.write(s, at, 8, n - 1)?;
            }
        }
        // the player markers' view, the byte at `[DS:D0C0]`: `048C(far, 0, 4, step)`, then `03BB`, the original's own
        Key::Up | Key::Down => {
            let step = c.read(ds, 0xA338 + u16::from(key == Key::Down), 8)?;
            let (o, s) = c.far(ds, 0xD0C0)?;
            for word in [s, o, 0, 4, i16::from(step as u8 as i8) as u16] {
                c.push(word)?;
            }
            c.invoke(
                super::action_graph::p_24bc_048c,
                true,
                0x24BC,
                0x048C,
                0x799B,
            )?;
            c.invoke(
                super::action_graph::p_0ab9_03bb,
                false,
                0x0AB9,
                0x03BB,
                0x799E,
            )?;
        }
        // `0256` toggles the speaker's byte `DS:A2EC`. [designed] The sound is the shell's and its routines are not ported:
        // the byte stays, and nothing of the match or the save depends on it (F634 §2)
        Key::F9 => c
            .presentation
            .push(serde_json::json!({"site":"232A:0256","kind":"speaker_toggle"})),
        // the team screen, the original's own `D5D6(1)`
        Key::Esc | Key::Return => {
            c.push(1)?;
            c.in_screen = true;
            let screen = c.invoke(
                super::action_graph::p_0ab9_d5d6,
                false,
                0x0AB9,
                0xD5D6,
                0x79AD,
            );
            c.in_screen = false;
            screen?;
        }
        // [confirmed: the listing `793A`: the poll upper-cases the code] `r` is `R` in play
        Key::R | Key::SmallR => stop_watching(c)?,
        Key::F10 => return Err("F10 ends the program".into()),
        // read and ignored in play
        Key::T
        | Key::Home
        | Key::End
        | Key::PageUp
        | Key::PageDown
        | Key::C
        | Key::F
        | Key::H
        | Key::N
        | Key::S
        | Key::U
        | Key::Y
        | Key::Ins
        | Key::P => {}
    }
    Ok(())
}

// [confirmed] Original00D6 renders the remaining-time digits through DD58/UI buffers.
// [designed] Clock counters/events remain compiled7B7B;this emits only display data.
pub(super) fn clock_display(c: &mut Cpu) -> Result<(), String> {
    let remaining = c.read(c.r[10], c.r[4].wrapping_add(4), 16)?;
    let mut mark =
        serde_json::json!({"site":"0AB9:00D6","kind":"remaining_time","value":remaining});
    // [confirmed: listing `0AB9:8358`–`836D`] A penalty displays its round in the kicking side's attribute.
    if c.observer.is_some() && c.call_chain().last() == Some(&(0x0AB9, 0x8370)) {
        let colour = c.peek(c.r[10], c.r[4].wrapping_add(2), 8)? as u8;
        mark["shoot_out_colour"] = serde_json::json!(colour);
    }
    c.presentation.push(mark);
    c.ret(false, 4)
}

// [confirmed] 1998:00CD→00AB restores the PIT divisor and interrupt vector only.
// Source0058/0096 performs no gameplay write;hardware ownership is external.
// Called at E470 immediately before the outer LEAVE/RET4;no later register consumer.
pub(super) fn restore_presentation_clock(c: &mut Cpu) -> Result<(), String> {
    c.presentation
        .push(serde_json::json!({"site":"1998:00CD","kind":"restore_presentation_clock"}));
    c.ret(true, 0)
}

// [confirmed:T41 statistics-boundary-r0001..r0004] Original045C changes only
// presentation pages/style,key state and stack;all other memory is unchanged.
// At7E2F the source caller restores its saved pitch before any watched tick.
// E45E is after the final watched walk-off. Other callers remain unsupported.
pub(super) fn statistics_display(c: &mut Cpu) -> Result<(), String> {
    // [designed: T252] the team screen's own entry (`D89B`), `DB68`'s (`DBBF`, the key `R`) and the unwatched match's
    // (`DFFB`), when the human's keys drive the match
    let from_screen = c.keys.is_some()
        && matches!(
            c.call_chain().last().copied(),
            Some((0x0AB9, 0xD8A0 | 0xDBC4 | 0xE000))
        );
    if !from_screen
        && !matches!(
            c.call_chain().last().copied(),
            Some((0x0AB9, 0x7E2F | 0xE45E))
        )
    {
        return Err("statistics display caller is outside the proven lifecycle boundary".into());
    }
    let mode = c.read(c.r[10], c.r[4].wrapping_add(4), 16)?;
    let wait = c.read(c.r[10], c.r[4].wrapping_add(6), 16)?;
    if mode > 1 || wait > 1 {
        return Err("unsupported statistics presentation arguments".into());
    }
    let ds = c.r[11];
    let goals = [c.read(ds, 0xD0C4, 8)?, c.read(ds, 0xD0C5, 8)?];
    let elapsed = c.read(ds, 0xD0B2, 16)?;
    let mut mark = serde_json::json!({"site":"1998:045C","kind":"statistics","mode":mode,"wait":wait!=0,"live_goals":goals,"elapsed":elapsed});
    let segment = 16 * usize::from(ds);
    let data = &c.e.image[segment..segment + 0x10000];
    super::native::statistics(data, &mut mark);
    // [confirmed: F624 §2.3 and `0AB9:D89B`] The team menu shows a one-key statistics board of its own.
    let team_menu = c.call_chain().last() == Some(&(0x0AB9, 0xD8A0));
    let team_statistics = team_menu.then(|| data.to_vec());
    if team_menu {
        mark["team_menu"] = serde_json::json!(true);
    }
    c.presentation.push(mark);
    // the screen waits for a key (`099B`) before it returns
    if from_screen && wait != 0 {
        let key = match team_statistics {
            Some(snapshot) => super::native::with_team_statistics(snapshot, || poll(c, At::Screen)),
            None => poll(c, At::Screen),
        }?;
        key.ok_or("the statistics wait for a key")?;
    }
    c.pc = (0x1998, 0x0812);
    c.write(ds, 0xDE88, 8, 0)?; // Original0812 clears the consumed presentation key.
    c.pc = (0x1998, 0x0818);
    c.ret(true, 4)
}

// [confirmed:T41/template-boundary-r0001] Source232A:052F→24BC:0000
// writes only the destination text page and restores DS/BP/SP. MainShown is
// presentation here;all lineup/substitution computations stay source-compiled.
pub(super) fn menu_template(c: &mut Cpu) -> Result<(), String> {
    let ss = c.r[10];
    let sp = c.r[4];
    let (header, header_segment) = c.far(ss, sp.wrapping_add(4))?;
    let (template, template_segment) = c.far(ss, sp.wrapping_add(8))?;
    let call = c.call_chain().last().copied();
    let supported = matches!(
        (template, call),
        (0x132E, Some((0x1B55, 0x346C)) | Some((0x0AB9, 0xD6D6)))
            | (0x6346, Some((0x1B55, 0x347B)))
            | (0x25CC, Some((0x0AB9, 0xD6E5)))
            | (0x4F20, Some((0x0AB9, 0x971A)))
            | (0x3B82, Some((0x1B55, 0x334F)))
            | (0x3D72, Some((0x0AB9, 0x9FE3)))
    );
    // [derived:archaeology1d6b5b9,CBF0;232A:052F..0545]
    // These editor callers use the same proven destination-page-only copy.
    // Admit them only under the owned fresh replacement controller.
    let editor_template = c.replacement.is_some()
        && c.read(c.r[11], 0xD0BA, 8)? == 1
        && c.call_chain().contains(&(0x0AB9, 0xD1FC))
        && matches!(
            (template, call),
            (0x22AC, Some((0x0AB9, 0xACA3)))
                | (0x4924, Some((0x0AB9, 0xACE3)))
                | (0x498C, Some((0x0AB9, 0xCDBB)))
                | (0x1D5E, Some((0x1B55, 0x479F)))
        );
    // [confirmed:T41/final-footer-r0001] E1BF is after all watched ticks.
    let footer = template == 0x4B12
        && call == Some((0x0AB9, 0xE1BF))
        && header == 0xDD58
        && c.watch_tick > 0
        && c.watch_pending.is_none()
        && c.read(c.r[11], 0xD0AE, 16)? == 0;
    // [confirmed: F636 §1] Both notice templates copy to MainShown.
    let debug_notice = c.debug_prompts.is_some()
        && matches!(
            (template, call),
            (0x2E06, Some((0x0AB9, 0x6AAB))) | (0x2E3C, Some((0x0AB9, 0x6ABC)))
        );
    // [confirmed:T41] the copy writes only the destination page: on the season machine's path, any template and caller
    if c.watch_trace.is_none()
        || !(c.inner_sites
            || ((supported || editor_template || debug_notice) && header == 0xDD5C)
            || footer)
        || header_segment != c.r[11]
        || template_segment != c.r[11]
    {
        return Err(format!("menu template outside proven presentation caller/page: template={template:04X} header={header:04X} call={call:?} chain={:?}",c.call_chain()));
    }
    let buffer = c.far(header_segment, header)?; // Requires the admitted typed presentation pointer.
    if header == 0xDD5C && c.keys.is_some() {
        super::cells::stored(c, buffer, (template, template_segment));
    }
    c.presentation
        .push(serde_json::json!({"site":"232A:052F","kind":"menu_template","template":template}));
    c.ret(true, 8)
}

// [confirmed:T41/ui-leaves-boundary-r0001] Text/name rendering affects only
// MainShown/style/stack. Preserve the numeric style writes from the source.
fn menu_text(c: &mut Cpu, root: u16, styled: bool) -> Result<(), String> {
    let sp = c.r[4];
    let ss = c.r[10];
    let ds = c.r[11];
    let (header, segment) = c.far(ss, sp.wrapping_add(4))?;
    let col = c.read(ss, sp.wrapping_add(8), 8)?;
    let row = c.read(ss, sp.wrapping_add(10), 8)?;
    // [confirmed: the listing `232A:06E5`-`076A`] a question `? (Y/N)` is printed on the bottom row of the pitch's page,
    // answered, and the row put back
    let question =
        header == 0xDD58 && c.keys.is_some() && c.call_chain().contains(&(0x232A, 0x0740));
    if c.watch_trace.is_none()
        || !(header == 0xDD5C || question)
        || segment != ds
        || col > 80
        || row == 0
        || row > 25
    {
        return Err("menu text outside proven presentation page/domain".into());
    }
    let mut buffer = c.far(ds, header)?;
    if question {
        // [designed: T252] it is drawn on the page the player is shown instead; the pitch's row is kept as it was, since
        // a step reads that page (`6F98`)
        let shown = c.far(ds, 0xDD5C)?;
        if c.asked_rows.is_empty() {
            let rows = [
                (shown, super::cells::hold_row(c, shown, row)),
                (buffer, super::cells::hold_row(c, buffer, row)),
            ];
            c.asked_rows.extend(rows);
        }
        buffer = shown;
    }
    let text = match c.keys {
        Some(_) => Some(c.far(ss, sp.wrapping_add(12))?),
        None => None,
    };
    if styled {
        let style = c.read(ss, sp.wrapping_add(16), 8)?;
        c.pc = (0x232A, 0x043B);
        c.write(ds, 0xDD64, 16, style)?;
    }
    if let Some(text) = text {
        super::cells::text(c, buffer, row, col, text, root == 0x0283);
    }
    c.presentation.push(serde_json::json!({"site":format!("232A:{root:04X}"),"kind":"menu_text","column":col,"row":row}));
    c.ret(true, if styled { 14 } else { 12 })
}
pub(super) fn menu_right_text(c: &mut Cpu) -> Result<(), String> {
    menu_text(c, 0x0283, false)
}
pub(super) fn menu_left_text(c: &mut Cpu) -> Result<(), String> {
    menu_text(c, 0x039D, false)
}
pub(super) fn menu_styled_text(c: &mut Cpu) -> Result<(), String> {
    menu_text(c, 0x041B, true)
}
pub(super) fn menu_team_name(c: &mut Cpu) -> Result<(), String> {
    if c.watch_trace.is_none() {
        return Err("team name outside watched presentation".into());
    }
    let col = c.read(c.r[10], c.r[4].wrapping_add(4), 8)?;
    let row = c.read(c.r[10], c.r[4].wrapping_add(6), 8)?;
    let club = c.read(c.r[10], c.r[4].wrapping_add(8), 16)?;
    if club > 176 || col > 80 || row == 0 || row > 25 {
        return Err("unsupported team-name presentation arguments".into());
    }
    c.enter(0)?;
    c.pc = (0x232A, 0x043B);
    c.write(c.r[11], 0xDD64, 16, 9)?;
    // only for a player: a run with no key source reads none of the names
    let buffer = match c.keys {
        Some(_) => Some(c.far(c.r[11], 0xDD5C)?),
        None => None,
    };
    if let Some(buffer) = buffer {
        super::cells::text(c, buffer, row, col, (0x0F10, c.r[11]), false);
    }
    if club != 0 {
        c.push(club)?;
        c.invoke(
            super::action_graph::p_1b55_0ea2,
            true,
            0x1B55,
            0x0EA2,
            0x0F0E,
        )?;
        c.pc = (0x1B55, 0x0F10);
        c.write(c.r[11], 0xDD64, 16, c.r[0] & 255)?;
        if let Some(buffer) = buffer {
            let (names, segment) = c.far(c.r[11], 0xD7B2)?;
            let name = names.wrapping_add(club.wrapping_mul(16)).wrapping_sub(16);
            super::cells::text(c, buffer, row, col, (name, segment), false);
        }
    }
    c.presentation.push(serde_json::json!({"site":"1B55:0EE3","kind":"team_name","club":club,"column":col,"row":row}));
    c.r[4] = c.r[5];
    c.r[5] = c.pop()?;
    c.ret(true, 6)
}
/// [confirmed: the listing `1B55:44DC`] The surname of `player`: the bytes of the pool `[DS:D7A2]` between his offset
/// and the next one's (`[DS:D7A6]`), ten at most. For drawing alone.
fn surname(c: &Cpu, player: u16) -> Result<Vec<u8>, String> {
    let (offsets, segment) = c.far(c.r[11], 0xD7A6)?;
    let (pool, pool_segment) = c.far(c.r[11], 0xD7A2)?;
    let word = |k: u16| {
        c.peek(segment, offsets.wrapping_add(k.wrapping_mul(2)), 16)
            .unwrap_or(0)
    };
    let (from, to) = (word(player), word(player + 1));
    Ok((from..to)
        .take(10)
        .map(|i| {
            c.peek(pool_segment, pool.wrapping_add(i), 8)
                .map_or(b' ', |v| v as u8)
        })
        .collect())
}
pub(super) fn menu_player_name(c: &mut Cpu) -> Result<(), String> {
    if c.watch_trace.is_none() {
        return Err("player name outside watched presentation".into());
    }
    let col = c.read(c.r[10], c.r[4].wrapping_add(4), 8)?;
    let row = c.read(c.r[10], c.r[4].wrapping_add(6), 8)?;
    let player = c.read(c.r[10], c.r[4].wrapping_add(8), 16)?;
    if player > 3920 || col > 80 || row == 0 || row > 25 {
        return Err("unsupported player-name presentation arguments".into());
    }
    if player != 0 {
        let (offset, segment) = c.far(c.r[11], 0xD7BA)?;
        c.pc = (0x1B55, 0x2070);
        let role = c.read(
            segment,
            offset.wrapping_add(player.wrapping_mul(8)).wrapping_add(6),
            8,
        )?;
        if role > 13 {
            return Err("unsupported player-name role style".into());
        }
        c.pc = (0x1B55, 0x2078);
        let style = c.read(c.r[11], 0x8708 + role, 8)?;
        if c.keys.is_some() {
            c.push(player)?;
            c.push(role)?;
            c.invoke(
                super::action_graph::p_1b55_724a,
                true,
                0x1B55,
                0x724A,
                0x2021,
            )?;
            let colour = c.r[0] & 255;
            c.pc = (0x232A, 0x043B);
            c.write(c.r[11], 0xDD64, 16, colour)?;
            let buffer = c.far(c.r[11], 0xDD5C)?;
            let (initials, segment) = c.far(c.r[11], 0xD7AA)?;
            let initial = c
                .peek(segment, initials.wrapping_add(player), 8)
                .map_or(b' ', |v| v as u8);
            super::cells::characters(c, buffer, row, col, &[initial], false);
            let surname = surname(c, player)?;
            super::cells::characters(c, buffer, row, col + 2, &surname, false);
            c.write(c.r[11], 0xDD64, 16, style)?;
            let letter = c.peek(c.r[11], 0x8716 + role, 8).map_or(b' ', |v| v as u8);
            super::cells::characters(c, buffer, row, col + 14, &[letter], false);
        }
        // the last print's style is what stays
        c.pc = (0x232A, 0x043B);
        c.write(c.r[11], 0xDD64, 16, style)?;
    }
    c.presentation.push(serde_json::json!({"site":"1B55:1FF1","kind":"player_name","player":player,"column":col,"row":row}));
    c.ret(true, 6)
}

// [confirmed:T41/formation-boundary-r0001] Original10AF counts roles before
// formatting an output string used only at33AE→0283 on MainShown. Retain the
// numeric algorithm and original local frame;emit structured counts for the UI.
pub(super) fn menu_formation(c: &mut Cpu) -> Result<(), String> {
    if c.watch_trace.is_none() || c.call_chain().last().copied() != Some((0x1B55, 0x33AE)) {
        return Err("formation outside proven presentation caller".into());
    }
    let ss = c.r[10];
    let ds = c.r[11];
    let sp = c.r[4];
    let club = c.read(ss, sp.wrapping_add(4), 16)?;
    let (output, segment) = c.far(ss, sp.wrapping_add(6))?;
    if club == 0 || club > 176 || segment != ss || output != c.r[5].wrapping_sub(0x106) {
        return Err("formation hidden-output frame differs".into());
    }
    c.enter(0x30A)?;
    let bp = c.r[5];
    c.pc = (0x1B55, 0x10B7);
    let (offset, segment) = c.far(ds, 0xD7C2)?;
    let club_offset = offset.wrapping_add((club - 1).wrapping_mul(62));
    c.write(ss, bp.wrapping_sub(10), 16, club_offset)?;
    c.write(ss, bp.wrapping_sub(8), 16, segment)?;
    c.write(ss, bp.wrapping_sub(4), 16, 0)?;
    c.write(ss, bp.wrapping_sub(2), 16, 0)?;
    for slot in 1..=11u16 {
        c.write(ss, bp.wrapping_sub(6), 16, slot)?;
        c.pc = (0x1B55, 0x10E3);
        let player = c.read(segment, club_offset.wrapping_add(2 * (slot - 1)), 16)?;
        c.push(player)?;
        c.invoke(
            super::action_graph::p_1b55_4f89,
            true,
            0x1B55,
            0x4F89,
            0x10EB,
        )?;
        if c.r[0] & 255 == 0 {
            let (offset, segment) = c.far(ds, 0xD7BA)?;
            let role = c.read(
                segment,
                offset.wrapping_add(player.wrapping_mul(8)).wrapping_add(6),
                8,
            )?;
            if role > 13 {
                return Err("unsupported formation role mapping".into());
            }
            c.pc = (0x1B55, 0x110E);
            let category = c.read(ds, 0x0F22 + role, 8)?;
            if category > 3 {
                return Err("unsupported formation role category".into());
            }
            let address = bp.wrapping_sub(4).wrapping_add(category);
            let value = c.read(ss, address, 8)?;
            let value = c.inc(value, 8);
            c.pc = (0x1B55, 0x1116);
            c.write(ss, address, 8, value)?;
        }
    }
    let mut counts = Vec::new();
    for index in 0..4 {
        counts.push(c.read(ss, bp.wrapping_sub(4).wrapping_add(index), 8)?);
    }
    // only for a player: the string is printed, nothing reads it
    let text = if c.keys.is_some() {
        format!("{}-{}-{}", counts[1], counts[2], counts[3])
    } else {
        String::new()
    };
    for (i, b) in [text.len() as u8]
        .into_iter()
        .chain(text.bytes())
        .enumerate()
    {
        // the hidden output is the caller's local, in the stack
        if c.keys.is_some() {
            c.write(ss, output.wrapping_add(i as u16), 8, u16::from(b))?;
        }
    }
    c.presentation.push(
        serde_json::json!({"site":"1B55:10AF","kind":"formation","club":club,"counts":counts}),
    );
    c.r[4] = bp;
    c.r[5] = c.pop()?;
    c.ret(true, 2)
}

// [confirmed:T41/grouped-integer-r0001] Native numeric implementation of
// 1B55:0F95 signed32 decimal grouping. Punctuation follows source0FE4/101E:1059;
// no original string asset or expected helper result is read at runtime.
pub(super) fn grouped_integer(c: &mut Cpu) -> Result<(), String> {
    let ss = c.r[10];
    let sp = c.r[4];
    let low = c.read(ss, sp.wrapping_add(4), 16)?;
    let high = c.read(ss, sp.wrapping_add(6), 16)?;
    let (output, segment) = c.far(ss, sp.wrapping_add(8))?;
    if segment != ss {
        return Err("grouped integer requires an owned stack output buffer".into());
    }
    let number = (u32::from(low) | (u32::from(high) << 16)) as i32;
    let digits = i64::from(number).abs().to_string();
    let mut text = Vec::new();
    if number < 0 {
        text.push(45u8);
    }
    for (index, digit) in digits.bytes().enumerate() {
        if index != 0 && (digits.len() - index) % 3 == 0 {
            text.push(44);
        }
        text.push(digit);
    }
    c.enter(0x11A)?;
    c.pc = (0x26C9, 0x0B85);
    c.write(segment, output, 8, text.len() as u16)?;
    for (index, byte) in text.into_iter().enumerate() {
        c.pc = (0x26C9, 0x0B8A);
        c.write(
            segment,
            output.wrapping_add(1 + index as u16),
            8,
            u16::from(byte),
        )?;
    }
    c.r[4] = c.r[5];
    c.r[5] = c.pop()?;
    c.ret(true, 4)
}

// [confirmed: the listings `1B55:142B`-`153F` and `1334`-`1428`] The fixture's title: the stage's name (`DS:0F30`, 16
// bytes a stage) and the round's (`DS:8826`, 8 bytes a week; in the cups' last weeks `1334`'s label), cut to 20 bytes,
// a last blank dropped. Every string is read from the player's executable (rule 17).
fn fixture_title_text(c: &mut Cpu, week: u16, stage: u16) -> Result<Vec<u8>, String> {
    fn text(c: &mut Cpu, segment: u16, offset: u16) -> Result<Vec<u8>, String> {
        let n = c.read(segment, offset, 8)?;
        (1..=n)
            .map(|i| Ok(c.read(segment, offset.wrapping_add(i), 8)? as u8))
            .collect()
    }
    const CODE: u16 = super::native::CODE_BASE + 0x1B55;
    let ds = c.r[11];
    let mut title = text(c, ds, 0x0F30 + 16 * stage)?;
    title.extend(text(c, CODE, 0x1429)?);
    title.truncate(20);
    let kind = c.read(ds, 0xA26A + week, 8)?;
    if kind == stage {
        title.extend(text(c, ds, 0x8826 + 8 * week)?);
        title.truncate(20);
    }
    if kind == 5 && (6..=8).contains(&stage) {
        let label = if week <= 0x16 {
            text(c, ds, 0x8826 + 8 * week)?
        } else {
            let at = match (stage, week) {
                (6, 0x39) => Some(0x1314),
                (6, _) => Some(0x132E),
                (_, 0x1B) => Some(0x12F8),
                (_, 0x21) => Some(0x12FF),
                (_, 0x27) => Some(0x1306),
                (_, 0x2B) => Some(0x130D),
                (7, 0x30) => Some(0x1314),
                (_, 0x30) => Some(0x131A),
                (_, 0x35) => Some(0x1324),
                _ => None,
            };
            let mut label = match at {
                Some(at) => text(c, CODE, at)?,
                None => Vec::new(),
            };
            label.truncate(10);
            label
        };
        title.extend(label);
        title.truncate(20);
    }
    if title.last() == Some(&b' ') {
        title.pop();
    }
    Ok(title)
}

// [confirmed:T41/fixture-title-boundary-r0001] Original142B changes only
// scratch and title output,which D75D passes only to projected MainShown text.
// [derived:T66;static1B55:142B..153F] Fresh week1/stage1 uses the same
// Pascal-string helpers and output-only path;its week<23 excludes1334.
// [confirmed:T122 archaeology af34416] The league machine's first title call is
// (week 54, stage 0) from the same D75D caller with the output at SS:BP-0x106;
// admit that exact pair alongside6/0,keeping caller/output ABI guards.
pub(super) fn menu_fixture_title(c: &mut Cpu) -> Result<(), String> {
    let ss = c.r[10];
    let sp = c.r[4];
    let week = c.read(ss, sp.wrapping_add(4), 8)?;
    let stage = c.read(ss, sp.wrapping_add(6), 8)?;
    let (output, segment) = c.far(ss, sp.wrapping_add(8))?;
    // [confirmed:T41] `142B` writes only its own scratch and the title's text. On the season machine's path the text is
    // written, since its screens are read back (an unwritten one showed the stack's old bytes); a capture-bound replay
    // only notes the call.
    if c.inner_sites {
        let title = fixture_title_text(c, week, stage)?;
        c.write(segment, output, 8, title.len() as u16)?;
        for (i, byte) in title.into_iter().enumerate() {
            c.write(
                segment,
                output.wrapping_add(1 + i as u16),
                8,
                u16::from(byte),
            )?;
        }
    }
    if !c.inner_sites
        && (c.watch_trace.is_none()
            || c.call_chain().last().copied() != Some((0x0AB9, 0xD75D))
            || !matches!((week, stage), (6, 0) | (1, 1) | (54, 0))
            || segment != ss
            || output != c.r[5].wrapping_sub(0x106))
    {
        return Err("fixture title outside proven presentation caller/arguments".into());
    }
    c.presentation.push(
        serde_json::json!({"site":"1B55:142B","kind":"fixture_title","week":week,"stage":stage}),
    );
    c.ret(true, 4)
}

// [confirmed:T41/menu-input-boundary-r0001] Down/Up/Return normalize to6/5/2;
// original0F8B/0EC4 computes cursor changes and consumes the external key.
// [designed] Reference controller uses the original harness's PLAY GAME intent:
// option3 at sourceD8A2/D8A6. No keys are supplied during watched gameplay ticks.
pub(super) fn continue_menu_key(c: &mut Cpu) -> Result<(), String> {
    let chain = c.call_chain();
    // [confirmed: F640] The selector reads its queued key or waits while the pitch is shown.
    if c.keys.is_some()
        && chain
            .iter()
            .any(|&(cs, ip)| cs == 0x0AB9 && (0xB6BD..0xBAD9).contains(&ip))
    {
        return screen_key(c);
    }
    // [designed: T252] with a key source, the team screen's waits are the human's: opened from a key point (`in_screen`),
    // or by the stoppage (`6B2F`'s call at `6BC6`), and the notice's read of its queued key (`6B07`)
    if c.keys.is_some()
        && (c.in_screen || chain.contains(&(0x0AB9, 0x6BC9)) || chain.contains(&(0x0AB9, 0x6B0C)))
    {
        return screen_key(c);
    }
    // [confirmed: the listing `7EA4`, `7ECF`: each half of extra time opens `D5D6(1)`] the human's too, asked as at half
    // time; a wait they leave unanswered walks to `PLAY GAME` as without a source (O10)
    if c.keys.is_some() && (chain.contains(&(0x0AB9, 0x7EA7)) || chain.contains(&(0x0AB9, 0x7ED2)))
    {
        let ds = c.r[11];
        if c.extra_screen.is_none() {
            let key = poll(c, At::Interval)?;
            c.extra_screen = Some(key.is_some());
            // the key that opened it is the screen's first: left in the program's queue for the wait below
            if let Some(key) = key {
                c.write(ds, 0xDE90, 16, key.code())?;
                c.write(ds, 0xDE8E, 16, 1)?;
            }
        }
        if c.extra_screen == Some(true) {
            if c.read(ds, 0xDE8E, 16)? != 0 {
                return screen_key(c);
            }
            match poll(c, At::Screen)? {
                Some(key) => {
                    c.write(ds, 0xDE90, 16, key.code())?;
                    c.write(ds, 0xDE8E, 16, 1)?;
                    c.reset_root_budget();
                    return screen_key(c);
                }
                None => c.extra_screen = Some(false),
            }
        }
    }
    let halftime = chain.ends_with(&[(0x0AB9, 0xD81C), (0x232A, 0x0FA6), (0x232A, 0x09A3)]);
    let players = chain.ends_with(&[(0x0AB9, 0xCE3D), (0x232A, 0x09A3)]);
    let final_screen = chain.ends_with(&[(0x0AB9, 0xE1C4), (0x232A, 0x09A3)])
        && c.watch_tick > 0
        && c.watch_pending.is_none()
        && c.read(c.r[11], 0xD0AE, 16)? == 0;
    // [designed: owner O9] in the penalty shoot-out (`E008`'s call of `8434`, on the season machine's path) the human
    // answers each screen with Return: the first name of the list, from the top
    let shoot_out = c.inner_sites && chain.contains(&(0x0AB9, 0xE101)) && !halftime;
    if c.watch_trace.is_none()
        || !(halftime || final_screen || shoot_out || (players && c.replacement.is_some()))
    {
        return Err("external menu input outside proven halftime/final controller".into());
    }
    let ss = c.r[10];
    let ds = c.r[11];
    c.pc = (0x24BC, 0x0C1A);
    // [confirmed: listing `24BC:0C1A`-`0C3B`] a key pushed back (`DS:DE8E` counts them, `DE90 ..` holds them) is taken
    // first, the queue moved down
    if shoot_out && c.read(ds, 0xDE8E, 16)? != 0 {
        let key = c.read(ds, 0xDE90, 16)?;
        for k in 0..9u16 {
            let next = c.read(ds, 0xDE92 + 2 * k, 16)?;
            c.write(ds, 0xDE90 + 2 * k, 16, next)?;
        }
        let left = c.read(ds, 0xDE8E, 16)? - 1;
        c.write(ds, 0xDE8E, 16, left)?;
        c.write(ds, 0xDE88, 16, key)?;
        c.write(ds, 0xDE8A, 16, key)?;
        c.r[0] = key;
        return c.ret(true, 0);
    }
    if c.read(ds, 0xDE8E, 16)? != 0 || c.read(ds, 0xDE8C, 16)? != 0 {
        return Err("external menu input requires empty original key queues".into());
    }
    let replacement_key = if c.replacement.is_some() {
        super::interval_replacement::key(c, halftime, players)?
    } else {
        None
    };
    let (key, current, intent) = if let Some(key) = replacement_key {
        (key, None, "interval_replacement")
    } else if final_screen {
        // [confirmed:T41/final-footer-r0001] Original Week.play presses n;
        // E1C8 uppercases it and E1EA exits the finished match screen.
        (110, None, "finish_match")
    } else if shoot_out {
        // [confirmed: the listing `847B`, F636 §5] first the message "penalty shoot out: hit any key", which any key ends
        // and which carries nothing on, then the order screen `7EF0` (called at `84CB`): there the human's key when there
        // is a source
        let key = if chain.contains(&(0x0AB9, 0x84CE)) {
            poll(c, At::Order)?.map_or(2, |key| key.code())
        } else {
            2
        };
        (key, None, "shoot_out")
    } else {
        // At0C17 entry BP belongs to099B;its saved BP is the0F8B frame.
        let menu_bp = c.read(ss, c.r[5], 16)?;
        let controller_bp = c.read(ss, menu_bp, 16)?;
        let count = c.read(ss, menu_bp.wrapping_add(6), 16)?;
        let (cursor, segment) = c.far(ss, menu_bp.wrapping_add(8))?;
        if count != 4 || segment != ss || cursor != controller_bp.wrapping_sub(5) {
            return Err("external menu input cursor/frame differs".into());
        }
        let current = c.read(segment, cursor, 8)?;
        if !(1..=4).contains(&current) {
            return Err("unsupported external menu cursor".into());
        }
        let key = if current < 3 {
            6
        } else if current > 3 {
            5
        } else {
            2
        };
        if key == 2 {
            // [designed: T252] a refused line-up sends `PLAY GAME` back for ever: with nobody to change it (no
            // goalkeeper after a forced change, T694) the run stops and says what the screen waits for
            c.play_pressed += 1;
            if c.play_pressed > 12 {
                return Err(super::native::REFUSED_UNATTENDED.into());
            }
        }
        (key, Some(current), "play_game")
    };
    c.pc = (0x24BC, 0x0C48);
    c.write(ds, 0xDE88, 16, key)?;
    c.pc = (0x24BC, 0x0C4D);
    c.write(ds, 0xDE8C, 16, 0)?;
    c.pc = (0x24BC, 0x0C53);
    c.write(ds, 0xDE8A, 16, key)?;
    c.xor(c.r[0], c.r[0], 16);
    c.r[0] = key;
    c.presentation.push(serde_json::json!({"site":"24BC:0C17","kind":"external_menu_key","intent":intent,"cursor_before":current,"key":key}));
    c.ret(true, 0)
}

/// [designed: T252] The wait of the team screen opened in play (`24BC:0C17`): a key the screen pushed back comes first
/// (`24BC:0C1A`-`0C3B`), else the human's. A screen waits: with no key the match cannot go on.
pub(super) fn screen_wait(c: &mut Cpu) -> Result<(), String> {
    let ds = c.r[11];
    c.pc = (0x24BC, 0x0C1A);
    let held = c.read(ds, 0xDE8E, 16)?;
    let code = if held != 0 {
        let code = c.read(ds, 0xDE90, 16)?;
        for k in 0..9u16 {
            let next = c.read(ds, 0xDE92 + 2 * k, 16)?;
            c.write(ds, 0xDE90 + 2 * k, 16, next)?;
        }
        c.write(ds, 0xDE8E, 16, held - 1)?;
        code
    } else {
        let code = poll(c, At::Screen)?
            .ok_or("the team screen waits for a key")?
            .code();
        // [designed: T252] the step limit is against a routine that runs away, not against how long the human stays:
        // it starts again at each of their keys
        c.reset_root_budget();
        code
    };
    c.pc = (0x24BC, 0x0C48);
    c.write(ds, 0xDE88, 16, code)?;
    c.pc = (0x24BC, 0x0C4D);
    c.write(ds, 0xDE8C, 16, 0)?;
    c.pc = (0x24BC, 0x0C53);
    c.write(ds, 0xDE8A, 16, code)?;
    c.r[0] = code;
    // the question was answered: its row goes back, on both pages
    while let Some((buffer, row)) = c.asked_rows.pop() {
        super::cells::restore_row(c, buffer, row);
    }
    Ok(())
}

fn screen_key(c: &mut Cpu) -> Result<(), String> {
    screen_wait(c)?;
    c.ret(true, 0)
}

// Native numeric validator;only construction/display of warning text is external.
pub(super) fn validate_menu_lineup(c: &mut Cpu) -> Result<(), String> {
    super::lineup_validation::run(c)
}

// [confirmed:T41/replacement-banner-r0002;staticd9e20a4 ADD0..AEB5]
// Numeric styles are computed by724A;
// the announcement restores Main's saved line. Names/template/delay belong to UI.
pub(super) fn replacement_announcement(c: &mut Cpu) -> Result<(), String> {
    if c.watch_trace.is_none() || c.call_chain().last().copied() != Some((0x0AB9, 0xAF62)) {
        return Err("replacement announcement outside proven caller".into());
    }
    let ss = c.r[10];
    let ds = c.r[11];
    let sp = c.r[4];
    let first = c.read(ss, sp.wrapping_add(2), 16)?;
    let second = c.read(ss, sp.wrapping_add(4), 16)?;
    if !(1..=3920).contains(&first) || !(1..=3920).contains(&second) {
        return Err("unsupported announcement player".into());
    }
    if c.read(ds, 0xDE8C, 16)? != 0 || c.read(ds, 0xDE8E, 16)? != 0 {
        return Err("announcement requires no pending external key".into());
    }
    c.enter(0x1A0)?;
    let mut colours = [0; 2];
    for (colour, (player, ret)) in colours.iter_mut().zip([(second, 0xAE16), (first, 0xAE4E)]) {
        let (offset, segment) = c.far(ds, 0xD7BA)?;
        let role = c.read(
            segment,
            offset.wrapping_add(player.wrapping_mul(8)).wrapping_add(6),
            8,
        )?;
        if role > 13 {
            return Err("unsupported announcement role".into());
        }
        c.push(player)?;
        c.push(role)?;
        c.invoke(super::action_graph::p_1b55_724a, true, 0x1B55, 0x724A, ret)?;
        c.pc = (0x232A, 0x043B);
        *colour = c.r[0] as u8;
        c.write(ds, 0xDD64, 16, u16::from(*colour))?;
    }
    c.presentation.push(serde_json::json!({
        "site": "0AB9:ADD0", "kind": "replacement_announcement",
        "first_player": first, "second_player": second, "colours": colours, "duration_seconds": 2
    }));
    c.r[4] = c.r[5];
    c.r[5] = c.pop()?;
    c.ret(false, 4)
}

// [derived:archaeology1d6b5b9,C866;232A:0098..00D2] The original helper
// copies a warning string even for a false predicate, then returns that same
// predicate byte. For false only, no dialog is called and all writes are local
// scratch. The caller immediately tests AL. Never admit a true/unproven dialog.
pub(super) fn replacement_guard_message(c: &mut Cpu) -> Result<(), String> {
    c.pc = (0x232A, 0x0098);
    let sp = c.r[4];
    let ss = c.r[10];
    let (text, segment) = c.far(ss, sp.wrapping_add(4))?;
    let predicate = c.read(ss, sp.wrapping_add(8), 8)?;
    let call = c.call_chain().last().copied();
    let local_warning =
        text == c.r[5].wrapping_sub(0x108) && segment == ss && call == Some((0x0AB9, 0xCA58));
    let literal_warning = segment == c.code_base.wrapping_add(0x0AB9)
        && matches!(
            (text, call),
            (0xC7CB, Some((0x0AB9, 0xC899)))
                | (0xC7E3, Some((0x0AB9, 0xC8E3)))
                | (0xC80E, Some((0x0AB9, 0xC92C)))
                | (0xC823, Some((0x0AB9, 0xCA07)))
                | (0xC85D, Some((0x0AB9, 0xCA8E)))
        );
    if c.replacement.is_none()
        || !c.call_chain().contains(&(0x0AB9, 0xD1FC))
        || c.read(c.r[11], 0xD0BA, 8)? != 1
        || predicate != 0
        || !(local_warning || literal_warning)
    {
        return Err(format!("replacement warning outside false witnessed guard: text={text:04X} predicate={predicate} call={call:?}"));
    }
    c.df = false;
    c.r[0] &= 0xFF00;
    c.presentation.push(serde_json::json!({"site":"232A:0098","kind":"false_replacement_guard","text_address":text,"predicate":predicate}));
    c.ret(true, 6)
}

// [derived:1d6b5b9,CA2B..CA58;1B55:44DC;26C9:0BD2] With the already
// computed predicate zero, the local name/suffix string feeds only the false
// warning above. Retain original stack cleanup; no string output is consumed.
// Refuse every other caller, buffer or predicate instead of inventing text.
pub(super) fn replacement_warning_name(c: &mut Cpu) -> Result<(), String> {
    let ss = c.r[10];
    let sp = c.r[4];
    let call = c.call_chain().last().copied();
    let player = c.read(ss, sp.wrapping_add(4), 16)?;
    let out = c.far(ss, sp.wrapping_add(6))?;
    if c.replacement.is_none()
        || call != Some((0x0AB9, 0xCA49))
        || !c.call_chain().contains(&(0x0AB9, 0xD1FC))
        || out != (c.r[5].wrapping_sub(0x108), ss)
        || player != 2592
        || c.read(ss, sp.wrapping_add(10), 8)? != 0
    {
        return Err("replacement name outside false witnessed warning".into());
    }
    c.presentation
        .push(serde_json::json!({"site":"1B55:44DC","kind":"false_warning_name","player":player}));
    c.ret(true, 2)
}
pub(super) fn replacement_warning_suffix(c: &mut Cpu) -> Result<(), String> {
    let ss = c.r[10];
    let sp = c.r[4];
    let call = c.call_chain().last().copied();
    if c.replacement.is_none()
        || call != Some((0x0AB9, 0xCA53))
        || !c.call_chain().contains(&(0x0AB9, 0xD1FC))
        || c.far(ss, sp.wrapping_add(4))? != (0xC850, c.code_base.wrapping_add(0x0AB9))
        || c.far(ss, sp.wrapping_add(8))? != (c.r[5].wrapping_sub(0x108), ss)
        || c.read(ss, sp.wrapping_add(12), 8)? != 0
    {
        return Err("replacement suffix outside false witnessed warning".into());
    }
    c.df = false;
    c.ret(true, 4)
}

#[cfg(test)]
mod replacement_tests {
    use super::*;
    fn warning_parent(c: &mut Cpu) -> Result<(), String> {
        let first = c.read(0, 0x1000, 8)?;
        c.push(first)?;
        c.push(c.r[9])?;
        let second = c.read(0, 0x1002, 16)?;
        c.push(second)?;
        let ret = c.read(0, 0x1004, 16)?;
        c.invoke(
            super::super::action_graph::p_232a_0098,
            true,
            0x232A,
            0x0098,
            ret,
        )?;
        c.ret(false, 0)
    }
    #[test]
    fn false_warning_projects_only_the_exact_non_dialog_source_case() {
        for (predicate, text, ret, root, success) in [
            (0, 0xC7CB, 0xC899, 0xD1FC, true),
            (1, 0xC7CB, 0xC899, 0xD1FC, false),
            (0, 0xC7E3, 0xC899, 0xD1FC, false),
            (0, 0xC7CB, 0xC8E3, 0xD1FC, false),
            (0, 0xC7CB, 0xC899, 0xD1FD, false),
        ] {
            let mut c = Cpu::new(crate::role_scores::image(Default::default()));
            c.r[9] = 0x0AB9;
            c.r[11] = 0;
            c.replacement = Some(super::super::interval_replacement::Intent::new(false));
            for (at, width, value) in [
                (0xD0BA, 8, 1),
                (0x1000, 8, predicate),
                (0x1002, 16, text),
                (0x1004, 16, ret),
            ] {
                c.write(0, at, width, value).unwrap();
            }
            let image = c.e.image.clone();
            let sp = c.r[4];
            let result = c.invoke(warning_parent, false, 0x0AB9, 0xD1DD, root);
            assert_eq!(result.is_ok(), success, "{result:?}");
            assert_eq!(
                c.e.image, image,
                "warning projection modified gameplay memory"
            );
            if success {
                assert_eq!(c.r[0] & 255, 0);
                assert_eq!(c.r[4], sp);
                assert_eq!(c.r[9], 0x0AB9);
            }
        }
    }
}

// [designed:T83] Shared live-image condition kernel boundary.
pub(super) fn post_match_condition(c: &mut Cpu) -> Result<(), String> {
    super::post_match::condition(c)
}

#[cfg(test)]
mod delay_tests {
    use super::*;

    #[test]
    fn on_the_machine_path_the_delay_returns_at_once_and_changes_nothing() {
        let mut c = Cpu::new(crate::role_scores::image(Default::default()));
        c.inner_sites = true;
        c.flat_memory = true;
        c.r[10] = 0x5000;
        c.r[4] = 0x8000;
        c.r[9] = 0x0AB9;
        // neither `DS:E0DA` nor the tick counter `DS:DE26` points at is held
        c.known = vec![false; c.e.image.len()];
        c.known[0x57F00..0x58000].fill(true);
        c.push(1).unwrap(); // the routine's argument
        let sp = c.r[4].wrapping_add(2);
        c.invoke(
            super::super::action_graph::p_24bc_19a6,
            true,
            0x24BC,
            0x19A6,
            0x6B0E,
        )
        .unwrap();
        assert_eq!((c.r[4], c.r[9]), (sp, 0x0AB9));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The delay called with `delay` in `[DS:D7D2]+2`: the word at the mouse poll's place, `SP` - 0x36.
    fn polled(delay: u16) -> u16 {
        let mut c = Cpu::new(crate::role_scores::image(Default::default()));
        c.inner_sites = true;
        c.flat_memory = true;
        c.r[10] = 0x5000;
        c.r[5] = 0x8000;
        c.r[4] = 0x7000;
        c.known = vec![true; c.e.image.len()];
        c.write(c.r[11], 0xD7D2, 16, 0).unwrap();
        c.write(c.r[11], 0xD7D4, 16, 0x4000).unwrap();
        c.write(0x4000, 2, 8, delay).unwrap();
        c.write(0x5000, 0x7000 - 0x36, 16, 0x1234).unwrap();
        sound_delay(&mut c).unwrap();
        c.read(0x5000, 0x7000 - 0x36, 16).unwrap()
    }

    /// [confirmed: archaeology T709] with a delay the poll leaves a `BP` 0x22 above its slot; [designed: O16] the mouse
    /// is present; at delay 0 there is no poll.
    #[test]
    fn the_delay_leaves_the_mouse_polls_word_unless_it_is_zero() {
        assert_eq!(polled(7), 0x7000 - 0x14);
        assert_eq!(polled(0), 0x1234);
    }
}
