//! [designed: T168] The rule differential's port side (`tools/diff_rules.py`). Reads
//! `<rule>\t<payload>` lines from stdin and prints one result line each: the rule is a port's
//! module path (`week::matchday`, ...), the payload that module's own format. A module whose
//! `diff` is still the stub answers `unported`. `identity` echoes the payload (the tool's self-test).
use std::io::BufRead;

type Rule = fn(&str) -> Option<String>;

fn rules() -> Vec<(&'static str, Rule)> {
    vec![
        ("week", onenil_season::week::diff),
        ("season_end::clubs", onenil_season::season_end::clubs::diff),
        ("new_game", onenil_season::new_game::diff),
        ("season_end::head", onenil_season::season_end::head::diff),
        (
            "season_end::history",
            onenil_season::season_end::history::diff,
        ),
        (
            "season_end::players",
            onenil_season::season_end::players::diff,
        ),
        ("transfers", onenil_season::transfers::diff),
        ("week::awards", onenil_season::week::awards::diff),
        ("week::team_repair", onenil_season::week::team_repair::diff),
        ("menu", onenil_season::menu::diff),
        ("week::stadium", onenil_season::week::stadium::diff),
        (
            "week::computer_team",
            onenil_season::week::computer_team::diff,
        ),
        ("week::contracts", onenil_season::week::contracts::diff),
        ("week::cups", onenil_season::week::cups::diff),
        ("week::duty", onenil_season::week::duty::diff),
        ("week::eligibility", onenil_season::week::eligibility::diff),
        ("week::european", onenil_season::week::european::diff),
        (
            "week::friendlies",
            onenil_season::week::european::friendly_diff,
        ),
        (
            "week::european_groups",
            onenil_season::week::european_groups::diff,
        ),
        ("week::finance", onenil_season::week::finance::diff),
        ("week::headless", onenil_season::week::headless::diff),
        (
            "week::human_contracts",
            onenil_season::week::human_contracts::diff,
        ),
        (
            "week::human_squads",
            onenil_season::week::human_squads::diff,
        ),
        ("week::income", onenil_season::week::income::diff),
        ("week::lineup_sort", onenil_season::week::lineup_sort::diff),
        ("week::scene_codes", onenil_season::week::scene_codes::diff),
        ("week::team_screen", onenil_season::week::team_screen::diff),
        ("week::team_setup", onenil_season::week::team_setup::diff),
        ("week::leave", onenil_season::week::leave::diff),
        ("week::cup_tail", onenil_season::week::cup_tail::diff),
        (
            "week::final_winner",
            onenil_season::week::european::final_diff,
        ),
        ("week::kit_colours", onenil_season::week::kit_colours::diff),
        (
            "week::league_round",
            onenil_season::week::league_round::diff,
        ),
        ("week::league_tail", onenil_season::week::league_tail::diff),
        ("week::managers", onenil_season::week::managers::diff),
        ("week::marking", onenil_season::week::marking::diff),
        ("week::match_play", onenil_season::week::match_play::diff),
        (
            "week::substitutions",
            onenil_season::week::substitutions::diff,
        ),
        ("week::market", onenil_season::week::market::diff),
        ("week::matchday", onenil_season::week::matchday::diff),
        ("week::new_players", onenil_season::week::new_players::diff),
        ("week::pause", onenil_season::week::pause::diff),
        ("week::prepare", onenil_season::week::prepare::diff),
        ("week::result", onenil_season::week::result::diff),
        ("week::short_step", onenil_season::week::short_step::diff),
        ("week::generated", onenil_season::week::short_step::diff),
        ("week::shown", onenil_season::week::shown::diff),
        ("week::squad_pass", onenil_season::week::squad_pass::diff),
        (
            "week::staff_ratings",
            onenil_season::week::staff_ratings::diff,
        ),
    ]
}

fn main() {
    let rules = rules();
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let (rule, payload) = line.split_once('\t').unwrap_or((line.as_str(), ""));
        let answer = if rule == "identity" {
            Some(payload.to_string())
        } else {
            match rules.iter().find(|(name, _)| *name == rule) {
                Some((_, run)) => run(payload),
                None => None,
            }
        };
        println!("{}", answer.unwrap_or_else(|| "unported".to_string()));
    }
}
