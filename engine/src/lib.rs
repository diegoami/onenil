//! First One-Nil 96 routine slice, not a whole match or emulator.
//!
//! [confirmed] RNG and D983 semantics: onenil-archaeology F02/F07/F09,
//! commit 7859d7d; T11/F11 at 78bdebc provides the recorded routine cases.
//! [designed] This image represents only the DS state touched by this slice;
//! scratch registers, stack locals and asynchronous timer writes are excluded.

use serde::{Deserialize, Serialize};

pub mod ai_selection;
pub mod cache_helpers;
pub mod cache_selection;
pub mod condition_refresh;
pub mod continuous;
pub mod event_effects;
pub mod extra_event;
pub mod goal_effects;
mod layout;
pub mod match_session;
mod native_image;
pub mod neutral_input;
pub mod placement;
pub mod player_cache;
pub mod post_score;
pub mod quick_match;
pub mod quick_reset;
pub mod ratings;
pub mod rearrangement;
pub mod replacement;
pub mod rng;
pub mod role_cache;
pub mod role_pairing;
pub mod role_scores;
pub mod scene_assignment;
pub mod scene_codes;
pub mod setup;
pub mod step_tail;
pub mod substitution;
pub mod substitution_rules;
pub mod terminal;
pub mod watched_ball;
pub mod watched_compiled;
pub mod watched_direction;
pub mod watched_kickoff;
pub mod watched_movement;
pub mod watched_setup;
pub mod watched_target;

const SEED: u16 = 0xA51C;
const RATINGS: u16 = 0xD674;
const GOALS: u16 = 0xD086;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Input {
    pub k: u16,
    pub seed: u16,
    pub ratings: [u16; 8],
    pub goals: [u8; 2],
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Draw {
    pub site: String,
    pub n: u16,
    pub seed_before: u16,
    pub seed_after: u16,
    pub value: u16,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Output {
    pub seed: u16,
    pub goals: [u8; 2],
}

#[derive(Clone, Debug, Deserialize)]
pub struct Case {
    pub schema: String,
    pub week: String,
    pub call: usize,
    pub input: Input,
    pub output: Output,
    pub draws: Vec<Draw>,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub seed: u16,
    pub goals: [u8; 2],
    pub draws: Vec<Draw>,
}

#[derive(Clone)]
pub struct Engine {
    image: native_image::Image,
}

impl Engine {
    pub fn new(input: &Input) -> Self {
        let mut engine = Self {
            image: vec![0; layout::IMAGE_LEN].into_boxed_slice().into(),
        };
        engine.put_word(SEED, input.seed);
        for (i, value) in input.ratings.iter().enumerate() {
            engine.put_word(RATINGS + 2 * i as u16, *value);
        }
        for (side, value) in input.goals.iter().enumerate() {
            engine.image[GOALS as usize + side] = *value;
        }
        engine
    }

    pub(crate) fn new_tracked(
        input: &Input,
        initial: &std::collections::BTreeMap<usize, u8>,
    ) -> Result<Self, String> {
        let mut engine = Self {
            image: native_image::Image::tracked(layout::IMAGE_LEN),
        };
        engine.image.resize(0x110000);
        engine.put_word(SEED, input.seed);
        for (index, value) in input.ratings.iter().enumerate() {
            engine.put_word(RATINGS + 2 * index as u16, *value);
        }
        for (side, value) in input.goals.iter().enumerate() {
            engine.image[GOALS as usize + side] = *value;
        }
        for (&address, &value) in initial {
            if address >= engine.image.len() {
                return Err("initial native support exceeds image".into());
            }
            engine.image[address] = value;
        }
        Ok(engine)
    }

    fn word(&self, offset: u16) -> u16 {
        let i = offset as usize;
        u16::from_le_bytes([self.image[i], self.image[i + 1]])
    }

    fn put_word(&mut self, offset: u16, value: u16) {
        let i = offset as usize;
        self.image[i..i + 2].copy_from_slice(&value.to_le_bytes());
    }

    fn draw(&mut self, n: u16, site: &str, draws: &mut Vec<Draw>) -> u16 {
        // [confirmed] F02: 24BC:0CDC, unsigned MUL and a wrapping low-word LCG.
        // The recorded seed input was read through the guest's DS:DE84 far pointer;
        // this slice stores that decoded word at its canonical DS:A51C location.
        let before = self.word(SEED);
        let value = rng::GameRng::engine().draw(&mut self.image, n, site);
        let after = self.word(SEED);
        draws.push(Draw {
            site: site.to_owned(),
            n,
            seed_before: before,
            seed_after: after,
            value,
        });
        value
    }

    pub fn quick_contests(&mut self, k: u16) -> Outcome {
        // [confirmed] F07 D983..DA3E: unsigned positive-chance loop; side 0 then 1.
        // Opponent/own rating-class pairs: midfield/midfield, defence/attack,
        // keeper/attack. These are return addresses of the six recorded call sites.
        let contests = [
            (2, 2, "0AB9:D9BD", "0AB9:D9CC"),
            (1, 3, "0AB9:D9E4", "0AB9:D9F3"),
            (0, 3, "0AB9:DA0B", "0AB9:DA1A"),
        ];
        let mut draws = Vec::new();
        for _ in 0..k {
            for side in 0..2u16 {
                let mut won = true;
                for &(opponent_class, own_class, opponent_site, own_site) in &contests {
                    let opponent_n = self.word(RATINGS + 4 * opponent_class + 2 * (side ^ 1));
                    let own_n = self.word(RATINGS + 4 * own_class + 2 * side);
                    let opponent = self.draw(opponent_n, opponent_site, &mut draws);
                    let own = self.draw(own_n, own_site, &mut draws);
                    // [confirmed] CMP/JLE, not an unsigned comparison; a tie loses.
                    if (own as i16) <= (opponent as i16) {
                        won = false;
                        break;
                    }
                }
                if won {
                    let address = (GOALS + side) as usize;
                    self.image[address] = self.image[address].wrapping_add(1);
                }
            }
        }
        Outcome {
            seed: self.word(SEED),
            goals: [self.image[GOALS as usize], self.image[GOALS as usize + 1]],
            draws,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(k: u16, seed: u16, ratings: [u16; 8], goals: [u8; 2]) -> Input {
        Input {
            k,
            seed,
            ratings,
            goals,
        }
    }

    #[test]
    fn zero_chances_preserve_the_entire_slice_image() {
        let mut engine = Engine::new(&input(0, 65535, [65535; 8], [255, 17]));
        let before = engine.image.clone();
        let result = engine.quick_contests(0);
        assert_eq!(engine.image, before);
        assert!(result.draws.is_empty());
        assert_eq!(result.seed, 65535);
        assert_eq!(result.goals, [255, 17]);
    }

    #[test]
    fn zero_arguments_still_draw_and_ties_do_not_score() {
        let mut engine = Engine::new(&input(1, 0, [0; 8], [3, 4]));
        let result = engine.quick_contests(1);
        assert_eq!(result.draws.len(), 4);
        assert_eq!(result.draws[0].seed_after, 0x1B0F);
        assert!(result.draws.iter().all(|d| d.n == 0 && d.value == 1));
        assert_eq!(result.goals, [3, 4]);
        assert_ne!(result.seed, 0);
    }

    #[test]
    fn comparison_is_signed_even_when_rating_and_draw_are_large() {
        let mut engine = Engine::new(&input(1, 1, [0, 0, 0, 0, 1, 65535, 1, 0], [0, 0]));
        let result = engine.quick_contests(1);
        assert_eq!(result.draws[0].value, 0x95CC);
        assert_eq!(result.draws[1].value, 1);
        // Signed 1 > -27188 advances side 0 into its second contest.
        assert_eq!(result.draws[2].site, "0AB9:D9E4");
        assert_eq!(result.draws[2].n, 0);
    }
}

/// [designed] Report the first divergence, rather than accepting a final score alone.
pub fn replay(case: &Case) -> Result<(), String> {
    let label = format!("{} call {}", case.week, case.call);
    if case.schema != "routine-case/1" {
        return Err(format!("{label}: unknown case schema {}", case.schema));
    }
    let got = Engine::new(&case.input).quick_contests(case.input.k);
    for (i, (actual, expected)) in got.draws.iter().zip(&case.draws).enumerate() {
        if actual != expected {
            return Err(format!(
                "{label}: draw {i}: expected {expected:?}, got {actual:?}"
            ));
        }
    }
    if got.draws.len() != case.draws.len() {
        return Err(format!(
            "{label}: draw count: expected {}, got {}",
            case.draws.len(),
            got.draws.len()
        ));
    }
    if got.seed != case.output.seed || got.goals != case.output.goals {
        return Err(format!(
            "{label}: output: expected {:?}, got seed={} goals={:?}",
            case.output, got.seed, got.goals
        ));
    }
    Ok(())
}

#[cfg(feature = "python")]
mod python {
    use super::*;
    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;

    #[pyclass]
    struct NativeDebugWatchedSession {
        session: std::sync::Mutex<watched_compiled::prepared::debug::DebugSession>,
    }

    #[pymethods]
    impl NativeDebugWatchedSession {
        #[staticmethod]
        #[pyo3(signature = (input_json, fixture, rules))]
        fn open(input_json: &str, fixture: &str, rules: &str) -> PyResult<Self> {
            use substitution_rules::SubstitutionRules;
            use watched_compiled::prepared::debug::{DebugSession, Fixture};
            let input = serde_json::from_str(input_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            let fixture = match fixture {
                "blackburn-psg" => Fixture::Fresh,
                "blackburn-psg-edited" => Fixture::Edited,
                "newcastle-blackburn" => Fixture::League,
                _ => return Err(PyValueError::new_err("unsupported debug fixture")),
            };
            let rules = match rules {
                "original" => SubstitutionRules::Original,
                "expanded" => SubstitutionRules::Expanded,
                _ => return Err(PyValueError::new_err("unsupported substitution rules")),
            };
            let session =
                DebugSession::open(input, fixture, rules).map_err(PyValueError::new_err)?;
            Ok(Self {
                session: std::sync::Mutex::new(session),
            })
        }

        fn set_starting_role(&self, club: u16, player: u16, role: u8) -> PyResult<String> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .set_starting_role(club, player, role)
                .map(|value| value.to_string())
                .map_err(PyValueError::new_err)
        }

        fn set_marking(&self, club: u16, player: u16, target: Option<u16>) -> PyResult<String> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .set_marking(club, player, target)
                .map(|value| value.to_string())
                .map_err(PyValueError::new_err)
        }

        fn set_team_instruction(&self, club: u16, item: u8, enabled: bool) -> PyResult<String> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .set_team_instruction(club, item, enabled)
                .map(|value| value.to_string())
                .map_err(PyValueError::new_err)
        }

        fn set_player_instruction(
            &self,
            club: u16,
            player: u16,
            item: u8,
            value: Option<bool>,
        ) -> PyResult<String> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .set_player_instruction(club, player, item, value)
                .map(|value| value.to_string())
                .map_err(PyValueError::new_err)
        }

        fn set_start_seed(&self, seed: u16) -> PyResult<()> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .set_start_seed(seed)
                .map_err(PyValueError::new_err)
        }

        fn set_unfit_starting_keeper(&self, club: u16, player: u16) -> PyResult<String> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .set_unfit_starting_keeper(club, player)
                .map(|value| value.to_string())
                .map_err(PyValueError::new_err)
        }

        fn select_reserve(&self, club: u16, outgoing: u16, incoming: u16) -> PyResult<String> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .select_reserve(club, outgoing, incoming)
                .map(|value| value.to_string())
                .map_err(PyValueError::new_err)
        }

        fn select_starter(&self, club: u16, outgoing: u16, incoming: u16) -> PyResult<String> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .select_starter(club, outgoing, incoming)
                .map(|value| value.to_string())
                .map_err(PyValueError::new_err)
        }

        fn kickoff(&self) -> PyResult<String> {
            let session = self
                .session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?;
            session
                .kickoff()
                .map(|value| value.to_string())
                .map_err(PyValueError::new_err)
        }

        fn pause_at_interval(&self, py: Python<'_>) -> PyResult<String> {
            py.detach(|| {
                self.session
                    .lock()
                    .map_err(|_| "debug session lock poisoned".to_owned())?
                    .pause_at_interval()
                    .map(|value| value.to_string())
            })
            .map_err(PyValueError::new_err)
        }

        fn queue_keeper_injury(&self, club: u16, tick: usize, player: u16) -> PyResult<()> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .queue_keeper_injury(club, tick, player)
                .map_err(PyValueError::new_err)
        }

        fn queue_notice_exchange(
            &self,
            club: u16,
            tick: usize,
            outgoing: u16,
            incoming: u16,
        ) -> PyResult<()> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .queue_notice_exchange(club, tick, outgoing, incoming)
                .map_err(PyValueError::new_err)
        }

        fn exchange(&self, club: u16, outgoing: u16, incoming: u16) -> PyResult<String> {
            self.session
                .lock()
                .map_err(|_| PyValueError::new_err("debug session lock poisoned"))?
                .exchange(club, outgoing, incoming)
                .map(|value| value.to_string())
                .map_err(PyValueError::new_err)
        }

        fn finish(&self, py: Python<'_>) -> PyResult<String> {
            py.detach(|| {
                self.session
                    .lock()
                    .map_err(|_| PyValueError::new_err("debug session lock poisoned"))
                    .map(|mut session| session.finish().to_string())
            })
        }
    }

    #[pyclass]
    struct NativePreparedWatchedSession {
        session: std::sync::Mutex<watched_compiled::prepared::Session>,
    }
    #[pymethods]
    impl NativePreparedWatchedSession {
        #[staticmethod]
        fn fresh(input_json: &str) -> PyResult<Self> {
            let input: watched_compiled::prepared::Input = serde_json::from_str(input_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            let session = watched_compiled::prepared::Session::new_fresh(input)
                .map_err(PyValueError::new_err)?;
            Ok(Self {
                session: std::sync::Mutex::new(session),
            })
        }
        #[staticmethod]
        fn edited(input_json: &str) -> PyResult<Self> {
            let input: watched_compiled::prepared::Input = serde_json::from_str(input_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            let session = watched_compiled::prepared::Session::new_edited(input)
                .map_err(PyValueError::new_err)?;
            Ok(Self {
                session: std::sync::Mutex::new(session),
            })
        }
        #[staticmethod]
        fn league(input_json: &str) -> PyResult<Self> {
            let input: watched_compiled::prepared::Input = serde_json::from_str(input_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            let session = watched_compiled::prepared::Session::new_league(input)
                .map_err(PyValueError::new_err)?;
            Ok(Self {
                session: std::sync::Mutex::new(session),
            })
        }
        fn pause_at_interval(&self, py: Python<'_>) -> PyResult<String> {
            py.detach(|| {
                let mut session = self
                    .session
                    .lock()
                    .map_err(|_| "prepared caller lock poisoned")?;
                session.pause_at_interval()?;
                let output = serde_json::json!({"history":session.interval_history()?,
                    "snapshot":session.interval_snapshot()?});
                serde_json::to_string(&output).map_err(|err| err.to_string())
            })
            .map_err(PyValueError::new_err)
        }
        fn apply_interval_replacement(&self) -> PyResult<String> {
            let mut session = self
                .session
                .lock()
                .map_err(|_| PyValueError::new_err("prepared caller lock poisoned"))?;
            let applied = session
                .apply_interval_replacement(false)
                .map_err(PyValueError::new_err)?;
            serde_json::to_string(&applied).map_err(|err| PyValueError::new_err(err.to_string()))
        }
        fn finish(&self, py: Python<'_>) -> PyResult<String> {
            // Computation owns only Rust state;let the server answer preparation
            // polls while its worker retains this one native session.
            py.detach(|| {
                let mut session = self
                    .session
                    .lock()
                    .map_err(|_| "prepared caller lock poisoned".to_owned())?;
                let result = match session.finish() {
                    Ok(ok) => serde_json::json!({"ok":ok}),
                    Err(error) => serde_json::json!({"error":error}),
                };
                serde_json::to_string(&result).map_err(|e| e.to_string())
            })
            .map_err(PyValueError::new_err)
        }
        #[new]
        fn new(input_json: &str) -> PyResult<Self> {
            let input: watched_compiled::prepared::Input = serde_json::from_str(input_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            let session =
                watched_compiled::prepared::Session::new(input).map_err(PyValueError::new_err)?;
            Ok(Self {
                session: std::sync::Mutex::new(session),
            })
        }
        fn snapshot(&self) -> PyResult<String> {
            let session = self
                .session
                .lock()
                .map_err(|_| PyValueError::new_err("prepared caller lock poisoned"))?;
            let out = session.snapshot().map_err(PyValueError::new_err)?;
            serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn observation(&self) -> PyResult<String> {
            let session = self
                .session
                .lock()
                .map_err(|_| PyValueError::new_err("prepared caller lock poisoned"))?;
            serde_json::to_string(&session.observation())
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn step(&self) -> PyResult<String> {
            let mut session = self
                .session
                .lock()
                .map_err(|_| PyValueError::new_err("prepared caller lock poisoned"))?;
            let out = session.advance().map_err(PyValueError::new_err)?;
            serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
        }
    }

    #[pyclass]
    struct NativeWatchedPreparation {
        prepared: crate::watched_setup::Preparation,
    }

    #[pyclass]
    struct NativeFreshWatchedPreparation {
        prepared: crate::watched_setup::Preparation,
    }
    #[pymethods]
    impl NativeFreshWatchedPreparation {
        #[new]
        fn new(input_json: &str) -> PyResult<Self> {
            let input: crate::watched_setup::Input = serde_json::from_str(input_json)
                .map_err(|error| PyValueError::new_err(error.to_string()))?;
            Ok(Self {
                prepared: crate::watched_setup::Preparation::new_fresh(input)
                    .map_err(PyValueError::new_err)?,
            })
        }
        fn snapshot(&self) -> PyResult<String> {
            let value = self.prepared.snapshot().map_err(PyValueError::new_err)?;
            serde_json::to_string(&value).map_err(|error| PyValueError::new_err(error.to_string()))
        }
        fn preparation(&self) -> PyResult<String> {
            serde_json::to_string(&self.prepared.preparation())
                .map_err(|error| PyValueError::new_err(error.to_string()))
        }
    }
    #[pyclass]
    struct NativeEditedWatchedPreparation {
        prepared: crate::watched_setup::Preparation,
    }
    #[pymethods]
    impl NativeEditedWatchedPreparation {
        #[new]
        fn new(input_json: &str) -> PyResult<Self> {
            let input: crate::watched_setup::Input = serde_json::from_str(input_json)
                .map_err(|error| PyValueError::new_err(error.to_string()))?;
            Ok(Self {
                prepared: crate::watched_setup::Preparation::new_edited(input)
                    .map_err(PyValueError::new_err)?,
            })
        }
        fn snapshot(&self) -> PyResult<String> {
            let value = self.prepared.snapshot().map_err(PyValueError::new_err)?;
            serde_json::to_string(&value).map_err(|error| PyValueError::new_err(error.to_string()))
        }
        fn preparation(&self) -> PyResult<String> {
            serde_json::to_string(&self.prepared.preparation())
                .map_err(|error| PyValueError::new_err(error.to_string()))
        }
    }
    #[pymethods]
    impl NativeWatchedPreparation {
        #[new]
        fn new(input_json: &str) -> PyResult<Self> {
            let input: crate::watched_setup::Input = serde_json::from_str(input_json)
                .map_err(|error| PyValueError::new_err(error.to_string()))?;
            Ok(Self {
                prepared: crate::watched_setup::Preparation::new(input)
                    .map_err(PyValueError::new_err)?,
            })
        }
        fn snapshot(&self) -> PyResult<String> {
            let value = self.prepared.snapshot().map_err(PyValueError::new_err)?;
            serde_json::to_string(&value).map_err(|error| PyValueError::new_err(error.to_string()))
        }
        fn preparation(&self) -> PyResult<String> {
            serde_json::to_string(&self.prepared.preparation())
                .map_err(|error| PyValueError::new_err(error.to_string()))
        }
    }

    #[pyclass]
    struct NativeExhibitionSession {
        session: crate::setup::Session,
    }
    #[pymethods]
    impl NativeExhibitionSession {
        #[new]
        fn new(data_json: &str) -> PyResult<Self> {
            let a: crate::setup::Data = serde_json::from_str(data_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            Ok(Self {
                session: crate::setup::Session::new(a).map_err(PyValueError::new_err)?,
            })
        }
        /// [confirmed:archaeology T100/T119/T123] The league preparation with
        /// Watch off, admitted from the same preparation/support as the watched
        /// session; the game's `CONFIG+0xF2` gate stays zero and setup selects
        /// the quick-start writes.
        #[staticmethod]
        fn league_quick(input_json: &str) -> PyResult<Self> {
            let input: watched_compiled::prepared::Input = serde_json::from_str(input_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            let cells = watched_compiled::prepared::support_cells(&input.support)
                .map_err(PyValueError::new_err)?;
            Ok(Self {
                session: crate::setup::Session::before_league_quick_call(
                    input.preparation.setup,
                    input.preparation.incoming,
                    &cells,
                )
                .map_err(PyValueError::new_err)?,
            })
        }
        #[staticmethod]
        fn fresh_quick(input_json: &str) -> PyResult<Self> {
            let input: watched_compiled::prepared::Input = serde_json::from_str(input_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            let cells = watched_compiled::prepared::support_cells(&input.support)
                .map_err(PyValueError::new_err)?;
            Ok(Self {
                session: crate::setup::Session::before_fresh_quick_call(
                    input.preparation.setup,
                    input.preparation.incoming,
                    &cells,
                )
                .map_err(PyValueError::new_err)?,
            })
        }
        fn phase(&self) -> &'static str {
            self.session.match_state.phase()
        }
        fn snapshot(&self) -> PyResult<String> {
            serde_json::to_string(&self.session.match_state.snapshot())
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn view_state(&self) -> PyResult<String> {
            serde_json::to_string(&self.session.match_state.view_state())
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn preparation(&self) -> PyResult<String> {
            serde_json::to_string(&self.session.preparation())
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn step(&mut self) -> PyResult<String> {
            let v = self
                .session
                .match_state
                .step()
                .map_err(PyValueError::new_err)?;
            serde_json::to_string(&v).map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn continue_without_changes(&mut self) -> PyResult<String> {
            let v = self
                .session
                .match_state
                .continue_without_changes()
                .map_err(PyValueError::new_err)?;
            serde_json::to_string(&v).map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn caller_points(&self) -> PyResult<String> {
            serde_json::to_string(self.session.match_state.caller_points())
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn result(&self) -> PyResult<String> {
            let v = self
                .session
                .match_state
                .result()
                .map_err(PyValueError::new_err)?;
            serde_json::to_string(&v).map_err(|e| PyValueError::new_err(e.to_string()))
        }
    }

    #[pyclass]
    struct NativeMatchSession {
        session: match_session::Session,
    }
    #[pymethods]
    impl NativeMatchSession {
        fn view_state(&self) -> PyResult<String> {
            serde_json::to_string(&self.session.view_state())
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
        #[new]
        fn new(admission_json: &str) -> PyResult<Self> {
            let a: match_session::Admission = serde_json::from_str(admission_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            Ok(Self {
                session: match_session::Session::new(a).map_err(PyValueError::new_err)?,
            })
        }
        fn phase(&self) -> &'static str {
            self.session.phase()
        }
        fn snapshot(&self) -> PyResult<String> {
            serde_json::to_string(&self.session.snapshot())
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn step(&mut self) -> PyResult<String> {
            let v = self.session.step().map_err(PyValueError::new_err)?;
            serde_json::to_string(&v).map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn continue_without_changes(&mut self) -> PyResult<String> {
            let v = self
                .session
                .continue_without_changes()
                .map_err(PyValueError::new_err)?;
            serde_json::to_string(&v).map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn caller_points(&self) -> PyResult<String> {
            serde_json::to_string(self.session.caller_points())
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn result(&self) -> PyResult<String> {
            let v = self.session.result().map_err(PyValueError::new_err)?;
            serde_json::to_string(&v).map_err(|e| PyValueError::new_err(e.to_string()))
        }
    }
    #[pyclass]
    struct NativeQuickMatch;
    #[pymethods]
    impl NativeQuickMatch {
        /// Play the admitted quick match from the preparation/support JSON and
        /// return the complete report (steps, draws, goals, events, score).
        #[staticmethod]
        fn play(profile: &str, input_json: &str) -> PyResult<String> {
            let profile = match profile {
                "league" => quick_match::Profile::League,
                "fresh" => quick_match::Profile::Fresh,
                other => {
                    return Err(PyValueError::new_err(format!(
                        "unknown quick-match profile {other}"
                    )))
                }
            };
            let mut session =
                quick_match::session(profile, input_json).map_err(PyValueError::new_err)?;
            let report = quick_match::play(&mut session).map_err(PyValueError::new_err)?;
            serde_json::to_string(&report).map_err(|error| PyValueError::new_err(error.to_string()))
        }
    }

    #[pyclass]
    struct NativeQuickSession {
        session: continuous::Session,
    }
    #[pymethods]
    impl NativeQuickSession {
        #[new]
        fn new(admission_json: &str) -> PyResult<Self> {
            let admission: continuous::Admission = serde_json::from_str(admission_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            Ok(Self {
                session: continuous::Session::new(admission).map_err(PyValueError::new_err)?,
            })
        }
        fn snapshot(&self) -> PyResult<String> {
            serde_json::to_string(&self.session.snapshot())
                .map_err(|e| PyValueError::new_err(e.to_string()))
        }
        fn step(&mut self) -> PyResult<String> {
            let out = self.session.step().map_err(PyValueError::new_err)?;
            serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
        }
    }

    #[pyclass]
    struct NativeWatchedCallerSession {
        session: std::sync::Mutex<watched_compiled::caller::CallerSession>,
    }
    #[pymethods]
    impl NativeWatchedCallerSession {
        #[new]
        fn new(input_json: &str, no_pending_key: bool) -> PyResult<Self> {
            let input: watched_compiled::action::State = serde_json::from_str(input_json)
                .map_err(|e| PyValueError::new_err(e.to_string()))?;
            let session = watched_compiled::caller::CallerSession::admit(&input, no_pending_key)
                .map_err(|e| PyValueError::new_err(e.message))?;
            Ok(Self {
                session: std::sync::Mutex::new(session),
            })
        }
        fn step(&self) -> PyResult<String> {
            let mut session = self
                .session
                .lock()
                .map_err(|_| PyValueError::new_err("watched caller lock poisoned"))?;
            let output = session
                .advance()
                .map_err(|e| PyValueError::new_err(e.message))?;
            serde_json::to_string(&output).map_err(|e| PyValueError::new_err(e.to_string()))
        }
    }
    #[pyfunction]
    fn watched_match(input_json: &str) -> PyResult<String> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Request {
            initial: watched_compiled::action::State,
            no_pending_key: bool,
        }
        let request: Request =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let output =
            match watched_compiled::watched_match::run(&request.initial, request.no_pending_key) {
                Ok(ok) => serde_json::json!({"ok":ok}),
                Err(error) => serde_json::json!({"error":error}),
            };
        serde_json::to_string(&output).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn watched_caller(input_json: &str) -> PyResult<String> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Request {
            initial: watched_compiled::action::State,
            steps: usize,
            no_pending_key: bool,
            clock_only: bool,
        }
        let r: Request =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        if !(1..=4096).contains(&r.steps) || r.clock_only && r.steps != 1 {
            return Err(PyValueError::new_err("invalid watched caller batch length"));
        }
        let result =
            match watched_compiled::caller::CallerSession::admit(&r.initial, r.no_pending_key) {
                Err(e) => serde_json::json!({"error":e}),
                Ok(mut session) => {
                    let mut outputs = Vec::new();
                    let mut failure = None;
                    for _ in 0..r.steps {
                        match if r.clock_only {
                            session.clock_boundary()
                        } else {
                            session.advance()
                        } {
                            Ok(o) => outputs.push(o),
                            Err(e) => {
                                failure = Some(e);
                                break;
                            }
                        }
                    }
                    if let Some(e) = failure {
                        serde_json::json!({"error":e})
                    } else {
                        serde_json::json!({"ok":outputs})
                    }
                }
            };
        serde_json::to_string(&result).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn watched_tick(input_json: &str) -> PyResult<String> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Request {
            initial: watched_compiled::action::State,
            steps: usize,
            no_pending_key: bool,
        }
        let request: Request =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        if !(1..=64).contains(&request.steps) {
            return Err(PyValueError::new_err("tick count outside1–64"));
        }
        let value = match watched_compiled::tick::TickSession::admit(
            &request.initial,
            request.no_pending_key,
        ) {
            Err(e) => serde_json::json!({"error":e}),
            Ok(mut session) => {
                let mut outputs = Vec::new();
                let mut failure = None;
                for _ in 0..request.steps {
                    match session.advance() {
                        Ok(out) => outputs.push(out),
                        Err(e) => {
                            failure = Some(e);
                            break;
                        }
                    }
                }
                if let Some(e) = failure {
                    serde_json::json!({"error":e})
                } else {
                    serde_json::json!({"ok":outputs})
                }
            }
        };
        serde_json::to_string(&value).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn watched_action(input_json: &str) -> PyResult<String> {
        let state: watched_compiled::action::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let value = match watched_compiled::action::advance(&state) {
            Ok(out) => serde_json::json!({"ok":out,"presentation":out.presentation}),
            Err(fault) => serde_json::json!({"error":fault}),
        };
        serde_json::to_string(&value).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn watched_select_target(input_json: &str) -> PyResult<String> {
        let state: watched_compiled::SelectionState =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = watched_compiled::select_target(&state).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn watched_adjust_target(input_json: &str) -> PyResult<String> {
        let state: watched_compiled::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = watched_compiled::advance(&state).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn watched_advance_ball(input_json: &str) -> PyResult<String> {
        let state: watched_ball::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = watched_ball::advance(&state).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction(name = "watched_kickoff")]
    fn initial_kickoff(input_json: &str) -> PyResult<String> {
        let state: watched_kickoff::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = watched_kickoff::advance(&state).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn watched_prepare_target(input_json: &str) -> PyResult<String> {
        let state: watched_target::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = watched_target::advance(&state).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn watched_choose_direction(input_json: &str) -> PyResult<String> {
        let state: watched_direction::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = watched_direction::advance(&state).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn watched_move_candidate(input_json: &str) -> PyResult<String> {
        let state: watched_movement::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = watched_movement::advance(&state).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn quick_contests(k: u16, seed: u16, ratings: Vec<u16>, goals: Vec<u8>) -> PyResult<String> {
        let ratings = ratings
            .try_into()
            .map_err(|_| PyValueError::new_err("eight rating words required"))?;
        let goals = goals
            .try_into()
            .map_err(|_| PyValueError::new_err("two goal bytes required"))?;
        let input = Input {
            k,
            seed,
            ratings,
            goals,
        };
        let out = Engine::new(&input).quick_contests(k);
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn goal_placement(input_json: &str) -> PyResult<String> {
        let input: placement::Input =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = placement::goal_placement(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn player_unavailable(id: u16, p15_sbyte8: i8, p15_byte11: u8) -> u8 {
        placement::unavailable(&placement::Player {
            id,
            p15_sbyte8,
            p15_byte11,
        })
    }

    #[pyfunction]
    fn apply_goal_effects(state_json: &str, request_json: &str) -> PyResult<String> {
        let state: goal_effects::State =
            serde_json::from_str(state_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let request: placement::GoalEffectRequest =
            serde_json::from_str(request_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let result =
            goal_effects::apply_goal_effects(&state, &request).map_err(PyValueError::new_err)?;
        serde_json::to_string(&result).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn composed_goal_effects(
        contest_json: &str,
        placement_json: &str,
        state_json: &str,
    ) -> PyResult<String> {
        let contest: Input =
            serde_json::from_str(contest_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let placement_input: placement::Input = serde_json::from_str(placement_json)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        let state: goal_effects::State =
            serde_json::from_str(state_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let mut engine = Engine::new(&contest);
        engine.quick_contests(contest.k);
        let placement_out = engine
            .place_goals(&placement_input)
            .map_err(PyValueError::new_err)?;
        let request = placement_out
            .callbacks
            .first()
            .ok_or_else(|| PyValueError::new_err("placement emitted no goal"))?;
        let seed_before = engine.goal_effect_seed();
        let effects = engine
            .apply_goal_effects(&state, request)
            .map_err(PyValueError::new_err)?;
        let seed_after = engine.goal_effect_seed();
        serde_json::to_string(
            &serde_json::json!({"placement": placement_out, "effects": effects,
            "seed_before": seed_before, "seed_after": seed_after}),
        )
        .map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn rate_side(input_json: &str) -> PyResult<String> {
        let input: ratings::Input = serde_json::from_str(input_json)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        let result = ratings::rate_side(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&result).map_err(|error| PyValueError::new_err(error.to_string()))
    }

    #[pyfunction]
    fn computed_rating_contests(sides_json: &str, request_json: &str) -> PyResult<String> {
        let sides: [ratings::Input; 2] = serde_json::from_str(sides_json)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        let request: ratings::ContestRequest = serde_json::from_str(request_json)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        let result = ratings::computed_contests(&sides, &request).map_err(PyValueError::new_err)?;
        serde_json::to_string(&result).map_err(|error| PyValueError::new_err(error.to_string()))
    }

    #[pyfunction]
    fn rate_player(input_json: &str) -> PyResult<String> {
        let input: ratings::PlayerInput = serde_json::from_str(input_json)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        let result = ratings::player_value(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&result).map_err(|error| PyValueError::new_err(error.to_string()))
    }

    #[pyfunction]
    fn rating_bonus(input_json: &str) -> PyResult<String> {
        let input: ratings::BonusInput = serde_json::from_str(input_json)
            .map_err(|error| PyValueError::new_err(error.to_string()))?;
        let result = ratings::club_bonus(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&result).map_err(|error| PyValueError::new_err(error.to_string()))
    }

    #[pyfunction]
    fn step_tail_prefix(input_json: &str) -> PyResult<String> {
        let input: step_tail::PrefixInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = step_tail::prefix(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn logical_clock(input_json: &str) -> PyResult<String> {
        let input: step_tail::ClockState =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = step_tail::advance_clock(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn placement_tail_prefix(placement_json: &str, prefix_json: &str) -> PyResult<String> {
        let placement: placement::Input = serde_json::from_str(placement_json)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        let input: step_tail::PrefixInput =
            serde_json::from_str(prefix_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = step_tail::composed_prefix(&placement, &input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn extra_event_decision(input_json: &str) -> PyResult<String> {
        let input: extra_event::Input =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = extra_event::decision(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn logical_event_effects(input_json: &str) -> PyResult<String> {
        let input: event_effects::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = event_effects::handler(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn post_score_strategy(input_json: &str) -> PyResult<String> {
        let input: post_score::Input =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = post_score::strategy(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn scene_code(input_json: &str) -> PyResult<String> {
        let input: scene_codes::CodeInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = scene_codes::code(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn scene_codes_refresh(input_json: &str) -> PyResult<String> {
        let input: scene_codes::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = scene_codes::refresh(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn pairing_range(input_json: &str) -> PyResult<String> {
        let input: role_pairing::RangeInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = role_pairing::range(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction(name = "role_pairing")]
    fn apply_role_pairing(input_json: &str) -> PyResult<String> {
        let input: role_pairing::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = role_pairing::pair(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn player_cache_refresh(input_json: &str) -> PyResult<String> {
        let input: player_cache::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = player_cache::refresh(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn managed_club(input_json: &str) -> PyResult<String> {
        let input: cache_helpers::ManagedInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = cache_helpers::managed(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn cached_roster_slot(input_json: &str) -> PyResult<String> {
        let input: cache_helpers::SlotInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = cache_helpers::slot(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn cached_side_boost(input_json: &str) -> PyResult<String> {
        let input: cache_helpers::BoostInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = cache_helpers::boost(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn role_cache_selection(input_json: &str) -> PyResult<String> {
        let input: role_cache::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = role_cache::select(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn role_table_rating(input_json: &str) -> PyResult<String> {
        let input: role_scores::TableInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = role_scores::table(&input).map_err(|e| PyValueError::new_err(e.to_string()))?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn role_scene_rating(input_json: &str) -> PyResult<String> {
        let input: role_scores::SceneInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = role_scores::scene(&input).map_err(|e| PyValueError::new_err(e.to_string()))?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn cached_player_rating(input_json: &str) -> PyResult<String> {
        let input: cache_selection::RatingInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = cache_selection::rating(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn cached_player_selector(input_json: &str) -> PyResult<String> {
        let input: cache_selection::SelectorInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = cache_selection::select(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn scene_positions(input_json: &str) -> PyResult<String> {
        let input: terminal::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = terminal::positions(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn proximity_selectors(input_json: &str) -> PyResult<String> {
        let input: terminal::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = terminal::proximity(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn terminal_rearrangement(input_json: &str) -> PyResult<String> {
        let input: terminal::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = terminal::terminal(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn quick_goal_reset(input_json: &str) -> PyResult<String> {
        let input: quick_reset::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = quick_reset::reset(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn placement_prefix_quick_reset(
        placement_json: &str,
        prefix_json: &str,
        input_json: &str,
    ) -> PyResult<String> {
        let placement: placement::Input = serde_json::from_str(placement_json)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        let prefix: step_tail::PrefixInput =
            serde_json::from_str(prefix_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let input: quick_reset::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out =
            quick_reset::composed(&placement, &prefix, &input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn placement_prefix_post_score(
        placement_json: &str,
        prefix_json: &str,
        input_json: &str,
    ) -> PyResult<String> {
        let placement: placement::Input = serde_json::from_str(placement_json)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        let prefix: step_tail::PrefixInput =
            serde_json::from_str(prefix_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let input: post_score::Input =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out =
            post_score::composed(&placement, &prefix, &input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn placement_prefix_event_effects(
        placement_json: &str,
        prefix_json: &str,
        decision_json: &str,
        input_json: &str,
    ) -> PyResult<String> {
        let placement: placement::Input = serde_json::from_str(placement_json)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        let prefix: step_tail::PrefixInput =
            serde_json::from_str(prefix_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let decision: extra_event::Input = serde_json::from_str(decision_json)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        let input: event_effects::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = event_effects::composed(&placement, &prefix, &decision, &input)
            .map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn extra_event_helper(
        input_json: &str,
        kind: &str,
        argument: u16,
        mode: u16,
        stack_word: Option<u16>,
    ) -> PyResult<u16> {
        let input: extra_event::Input =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        extra_event::helper(&input, kind, argument, mode, stack_word).map_err(PyValueError::new_err)
    }
    #[pyfunction]
    fn placement_prefix_extra_event(
        placement_json: &str,
        prefix_json: &str,
        input_json: &str,
    ) -> PyResult<String> {
        let placement: placement::Input = serde_json::from_str(placement_json)
            .map_err(|e| PyValueError::new_err(e.to_string()))?;
        let prefix: step_tail::PrefixInput =
            serde_json::from_str(prefix_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let input: extra_event::Input =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out =
            extra_event::composed(&placement, &prefix, &input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn apply_byte6(input_json: &str) -> PyResult<String> {
        let input: goal_effects::Byte6Input =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        serde_json::to_string(&goal_effects::byte6(&input))
            .map_err(|e| PyValueError::new_err(e.to_string()))
    }

    #[pyfunction]
    fn assign_scene(input_json: &str) -> PyResult<String> {
        let input: scene_assignment::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = scene_assignment::assign(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn rebuild_scene(input_json: &str) -> PyResult<String> {
        let input: scene_assignment::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = scene_assignment::rebuild(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn rearrange(input_json: &str) -> PyResult<String> {
        let input: rearrangement::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = rearrangement::rearrange(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn rating_flags(input_json: &str) -> PyResult<String> {
        let input: replacement::FlagsInput =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = replacement::flags(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn replace_player(input_json: &str) -> PyResult<String> {
        let input: replacement::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = replacement::replace(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn ai_select(input_json: &str) -> PyResult<String> {
        let input: ai_selection::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = ai_selection::select(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn substitutions(input_json: &str) -> PyResult<String> {
        let input: substitution::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = substitution::dispatch(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pyfunction]
    fn neutral_match_input(input_json: &str) -> PyResult<String> {
        let input: neutral_input::State =
            serde_json::from_str(input_json).map_err(|e| PyValueError::new_err(e.to_string()))?;
        let out = neutral_input::neutral(&input).map_err(PyValueError::new_err)?;
        serde_json::to_string(&out).map_err(|e| PyValueError::new_err(e.to_string()))
    }
    #[pymodule]
    fn onenil_engine(module: &Bound<'_, PyModule>) -> PyResult<()> {
        module.add_class::<NativeQuickSession>()?;
        module.add_class::<NativeQuickMatch>()?;
        module.add_class::<NativeWatchedCallerSession>()?;
        module.add_class::<NativeMatchSession>()?;
        module.add_class::<NativeExhibitionSession>()?;
        module.add_class::<NativeWatchedPreparation>()?;
        module.add_class::<NativeFreshWatchedPreparation>()?;
        module.add_class::<NativeEditedWatchedPreparation>()?;
        module.add_class::<NativePreparedWatchedSession>()?;
        module.add_class::<NativeDebugWatchedSession>()?;
        module.add_function(wrap_pyfunction!(watched_move_candidate, module)?)?;
        module.add_function(wrap_pyfunction!(watched_choose_direction, module)?)?;
        module.add_function(wrap_pyfunction!(watched_prepare_target, module)?)?;
        module.add_function(wrap_pyfunction!(initial_kickoff, module)?)?;
        module.add_function(wrap_pyfunction!(watched_advance_ball, module)?)?;
        module.add_function(wrap_pyfunction!(watched_adjust_target, module)?)?;
        module.add_function(wrap_pyfunction!(watched_select_target, module)?)?;
        module.add_function(wrap_pyfunction!(watched_action, module)?)?;
        module.add_function(wrap_pyfunction!(watched_tick, module)?)?;
        module.add_function(wrap_pyfunction!(watched_caller, module)?)?;
        module.add_function(wrap_pyfunction!(watched_match, module)?)?;
        module.add_function(wrap_pyfunction!(quick_contests, module)?)?;
        module.add_function(wrap_pyfunction!(goal_placement, module)?)?;
        module.add_function(wrap_pyfunction!(player_unavailable, module)?)?;
        module.add_function(wrap_pyfunction!(apply_goal_effects, module)?)?;
        module.add_function(wrap_pyfunction!(apply_byte6, module)?)?;
        module.add_function(wrap_pyfunction!(composed_goal_effects, module)?)?;
        module.add_function(wrap_pyfunction!(rate_side, module)?)?;
        module.add_function(wrap_pyfunction!(computed_rating_contests, module)?)?;
        module.add_function(wrap_pyfunction!(rate_player, module)?)?;
        module.add_function(wrap_pyfunction!(rating_bonus, module)?)?;
        module.add_function(wrap_pyfunction!(step_tail_prefix, module)?)?;
        module.add_function(wrap_pyfunction!(logical_clock, module)?)?;
        module.add_function(wrap_pyfunction!(placement_tail_prefix, module)?)?;
        module.add_function(wrap_pyfunction!(extra_event_decision, module)?)?;
        module.add_function(wrap_pyfunction!(logical_event_effects, module)?)?;
        module.add_function(wrap_pyfunction!(post_score_strategy, module)?)?;
        module.add_function(wrap_pyfunction!(quick_goal_reset, module)?)?;
        module.add_function(wrap_pyfunction!(scene_code, module)?)?;
        module.add_function(wrap_pyfunction!(scene_codes_refresh, module)?)?;
        module.add_function(wrap_pyfunction!(pairing_range, module)?)?;
        module.add_function(wrap_pyfunction!(apply_role_pairing, module)?)?;
        module.add_function(wrap_pyfunction!(player_cache_refresh, module)?)?;
        module.add_function(wrap_pyfunction!(managed_club, module)?)?;
        module.add_function(wrap_pyfunction!(cached_roster_slot, module)?)?;
        module.add_function(wrap_pyfunction!(cached_side_boost, module)?)?;
        module.add_function(wrap_pyfunction!(role_cache_selection, module)?)?;
        module.add_function(wrap_pyfunction!(role_table_rating, module)?)?;
        module.add_function(wrap_pyfunction!(role_scene_rating, module)?)?;
        module.add_function(wrap_pyfunction!(cached_player_rating, module)?)?;
        module.add_function(wrap_pyfunction!(cached_player_selector, module)?)?;
        module.add_function(wrap_pyfunction!(scene_positions, module)?)?;
        module.add_function(wrap_pyfunction!(proximity_selectors, module)?)?;
        module.add_function(wrap_pyfunction!(terminal_rearrangement, module)?)?;

        module.add_function(wrap_pyfunction!(placement_prefix_quick_reset, module)?)?;
        module.add_function(wrap_pyfunction!(placement_prefix_post_score, module)?)?;
        module.add_function(wrap_pyfunction!(placement_prefix_event_effects, module)?)?;
        module.add_function(wrap_pyfunction!(extra_event_helper, module)?)?;
        module.add_function(wrap_pyfunction!(placement_prefix_extra_event, module)?)?;
        module.add_function(wrap_pyfunction!(assign_scene, module)?)?;
        module.add_function(wrap_pyfunction!(rebuild_scene, module)?)?;
        module.add_function(wrap_pyfunction!(rearrange, module)?)?;
        module.add_function(wrap_pyfunction!(rating_flags, module)?)?;
        module.add_function(wrap_pyfunction!(replace_player, module)?)?;
        module.add_function(wrap_pyfunction!(ai_select, module)?)?;
        module.add_function(wrap_pyfunction!(substitutions, module)?)?;
        module.add_function(wrap_pyfunction!(neutral_match_input, module)?)?;
        module.add("__version__", env!("CARGO_PKG_VERSION"))?;
        module.add("__debug_assertions__", cfg!(debug_assertions))
    }
}

#[cfg(test)]
mod shared_image_tests;
