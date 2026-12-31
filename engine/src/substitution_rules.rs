//! [designed: T292] Shared rule profile for season and local watched evaluation.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SubstitutionRules {
    #[default]
    Original,
    Expanded,
}

pub const COMPETITIVE_RESERVE_PLACES: u8 = 6;
pub const COMPETITIVE_SUBSTITUTIONS: u8 = 5;

pub fn expanded_allowance(eligible: u8, competitive: bool) -> u8 {
    if competitive {
        eligible.min(COMPETITIVE_SUBSTITUTIONS)
    } else {
        eligible
    }
}
