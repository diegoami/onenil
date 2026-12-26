//! [designed] Experimental native framebuffer adapter; no browser or network runtime.
use crate::{application::Application, controller::Key, render::Renderer};
use minifb::{InputCallback, Key as NativeKey, Window, WindowOptions};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
struct Input(Arc<Mutex<Vec<NativeKey>>>, Arc<Mutex<String>>);
impl InputCallback for Input {
    fn add_char(&mut self, c: u32) {
        if let Some(c) = char::from_u32(c) {
            self.1.lock().unwrap().push(c);
        }
    }
    fn set_key_state(&mut self, key: NativeKey, pressed: bool) {
        if pressed {
            self.0.lock().unwrap().push(key);
        }
    }
}
pub fn run(
    root: PathBuf,
    font: PathBuf,
    save: PathBuf,
    load: bool,
    choose: bool,
    observe: Option<PathBuf>,
    league: Option<PathBuf>,
) -> Result<(), String> {
    let mut app = Application::new_with_league(root, save, load, league)?;
    if choose {
        app.choose_save();
    } else if !load {
        app.startup();
    }
    let mut renderer = Renderer::new(&font)?;
    let mut window = Window::new(
        "One-Nil | saved club prototype",
        1440,
        900,
        WindowOptions {
            resize: true,
            ..WindowOptions::default()
        },
    )
    .map_err(|e| e.to_string())?;
    window.set_target_fps(60);
    let input = Arc::new(Mutex::new(Vec::new()));
    let typed_chars = Arc::new(Mutex::new(String::new()));
    window.set_input_callback(Box::new(Input(input.clone(), typed_chars.clone())));
    let mut last_observation = Vec::new();
    let mut last_visual = Vec::new();
    let mut scaled = Vec::new();
    let mut last_size = (0, 0);
    while window.is_open() && !app.controller.close_requested {
        // [designed:T209] read before the keys: the key that opens a name's prompt is not typed into it
        let typing = app.controller.typing();
        let typing_name = app.controller.typing_name();
        let chars = std::mem::take(&mut *typed_chars.lock().unwrap());
        if typing {
            for c in chars
                .chars()
                .filter(|c| !c.is_control() && (*c != ' ' || typing_name))
            {
                app.key(Key::Char(c));
            }
        }
        for key in std::mem::take(&mut *input.lock().unwrap()) {
            let mapped = match key {
                NativeKey::Up => Some(Key::Up),
                NativeKey::Down => Some(Key::Down),
                NativeKey::Left => Some(Key::Left),
                NativeKey::Right => Some(Key::Right),
                NativeKey::PageUp => Some(Key::PageUp),
                NativeKey::PageDown => Some(Key::PageDown),
                NativeKey::Home => Some(Key::Home),
                NativeKey::End => Some(Key::End),
                NativeKey::Enter => Some(Key::Enter),
                NativeKey::Escape => Some(Key::Escape),
                NativeKey::Space => Some(Key::Space),
                NativeKey::Insert => Some(Key::Insert),
                NativeKey::Tab
                    if !(window.is_key_down(NativeKey::LeftShift)
                        || window.is_key_down(NativeKey::RightShift)) =>
                {
                    Some(Key::Tab)
                }
                NativeKey::Delete => Some(Key::Delete),
                NativeKey::Backspace => Some(Key::Backspace),
                NativeKey::F7 => Some(Key::F7),
                NativeKey::F9 => Some(Key::F9),
                NativeKey::F10 => Some(Key::F10),
                NativeKey::Y => Some(Key::Y),
                NativeKey::N => Some(Key::N),
                NativeKey::T => Some(Key::T),
                NativeKey::R
                    if (window.is_key_down(NativeKey::LeftShift)
                        || window.is_key_down(NativeKey::RightShift)) =>
                {
                    Some(Key::ShiftR)
                }
                NativeKey::R => Some(Key::R),
                NativeKey::H => Some(Key::H),
                NativeKey::S => Some(Key::S),
                NativeKey::P => Some(Key::P),
                NativeKey::L => Some(Key::L),
                NativeKey::F => Some(Key::F),
                NativeKey::U => Some(Key::U),
                NativeKey::C => Some(Key::C),
                NativeKey::E => Some(Key::Exhibition),
                _ => None,
            };
            // [derived: #567, F624, F254 at onenil-archaeology 88078834] Space is a command outside name entry.
            let typed = match mapped {
                Some(Key::Space) => typing_name,
                Some(
                    Key::Y
                    | Key::N
                    | Key::T
                    | Key::R
                    | Key::ShiftR
                    | Key::H
                    | Key::S
                    | Key::P
                    | Key::L
                    | Key::F
                    | Key::U
                    | Key::C
                    | Key::Exhibition,
                ) => typing,
                _ => false,
            };
            if let Some(key) = mapped.filter(|_| !typed) {
                app.key(key);
            }
        }
        app.update();
        let visual = serde_json::to_vec(&app.snapshot()).map_err(|e| e.to_string())?;
        let changed = visual != last_visual;
        if changed {
            renderer.draw(&app.controller);
            last_visual = visual;
        }
        let (w, h) = window.get_size();
        if w == 0 || h == 0 {
            window.update();
            continue;
        }
        if changed || last_size != (w, h) {
            scaled = renderer.scaled(w, h);
            last_size = (w, h);
        }
        window
            .update_with_buffer(&scaled, w, h)
            .map_err(|e| e.to_string())?;
        if let Some(path) = observe
            .as_ref()
            .filter(|_| changed || last_observation.is_empty())
        {
            let bytes = serde_json::to_vec(&renderer.observed(app.snapshot()))
                .map_err(|e| e.to_string())?;
            if bytes != last_observation {
                let temporary = path.with_extension("tmp");
                std::fs::write(&temporary, &bytes).map_err(|e| e.to_string())?;
                std::fs::rename(temporary, path).map_err(|e| e.to_string())?;
                last_observation = bytes;
            }
        }
    }
    Ok(())
}
