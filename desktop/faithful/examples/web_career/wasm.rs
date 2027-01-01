//! [designed: T311] Browser worker I/O. Only reading a command can yield.
use super::{run, Command, Mode};
use onenil_campaign::{exe::Exe, world::League};
use onenil_season::SubstitutionRules;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

static INPUT: Mutex<Vec<u8>> = Mutex::new(Vec::new());
const MAX_FILE: usize = 1024 * 1024;

#[link(wasm_import_module = "career")]
unsafe extern "C" {
    fn receive_command(buffer: *mut u8, capacity: usize) -> usize;
    fn send_reply(buffer: *const u8, size: usize);
    fn save_committed(buffer: *const u8, size: usize);
}

pub(super) fn read_command() -> Result<Option<Command>, String> {
    let mut data = [0; 1024];
    // The browser bridge fills at most capacity bytes in the suspended call.
    let len = unsafe { receive_command(data.as_mut_ptr(), data.len()) };
    if len == 0 {
        return Ok(None);
    }
    serde_json::from_slice(data.get(..len).unwrap_or_default())
        .map(Some)
        .map_err(|_| "Unsupported career command.".into())
}

pub(super) fn reply(message: &Value) -> Result<(), String> {
    let data = serde_json::to_vec(message).map_err(|error| error.to_string())?;
    // The bridge copies each reply before returning control.
    unsafe { send_reply(data.as_ptr(), data.len()) };
    Ok(())
}

#[unsafe(no_mangle)]
pub extern "C" fn career_input(size: usize) -> *mut u8 {
    if size > 3 * MAX_FILE {
        return std::ptr::null_mut();
    }
    let mut input = INPUT.lock().expect("browser input");
    input.resize(size, 0);
    input.as_mut_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn career_start(
    save_len: usize,
    league_len: usize,
    expanded: bool,
    mode: u32,
    start_minutes: u32,
    new_minutes: u32,
) {
    let loaded = || {
        let input = std::mem::take(&mut *INPUT.lock().expect("browser input"));
        let end = save_len
            .checked_add(league_len)
            .filter(|&end| end < input.len())
            .ok_or("Choose compatible One-Nil 96 files.")?;
        let mode = match mode {
            0 => Mode::Load,
            1 => Mode::New,
            2 => Mode::Archive,
            _ => return Err("Choose a supported career entry point.".into()),
        };
        if (mode == Mode::New) != (save_len == 0)
            || !(1..=MAX_FILE).contains(&league_len)
            || save_len > MAX_FILE
            || input.len() - end > MAX_FILE
        {
            return Err("The career files are incomplete or too large.".into());
        }
        let exe = Arc::new(Exe::from_packed(&input[end..])?);
        let league = League::new(input[save_len..end].to_vec())?;
        let rules = if expanded {
            SubstitutionRules::Expanded
        } else {
            SubstitutionRules::Original
        };
        let clock = |minutes: u32| (((minutes / 60) % 24) as u8, (minutes % 60) as u8);
        run(
            exe,
            league,
            input[..save_len].to_vec(),
            rules,
            mode,
            [clock(start_minutes), clock(new_minutes)],
            |world| {
                let save = world.save_bytes();
                // Export the committed save before sending the new dashboard.
                unsafe { save_committed(save.as_ptr(), save.len()) };
                Ok(())
            },
        )
    };
    if let Err(error) = loaded() {
        let _ = reply(&json!({"error": error}));
    }
}
