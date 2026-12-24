#![recursion_limit = "256"]
//! [designed] Desktop feasibility controller; original evidence in docs/desktop-feasibility.md.
pub mod application;
pub mod asking;
pub mod campaign_match;
pub mod contract_screen;
pub mod cashflow;
pub mod controller;
pub mod cups;
pub mod editor;
pub mod match_view;
pub mod new_game;
pub mod original_screen;
pub mod player_panel;
pub mod player_screen;
pub mod other_teams;
pub mod squad_screen;
pub mod statistics;
pub mod history;
#[cfg(feature = "raster")]
pub mod render;
#[cfg(feature = "software")]
pub mod software;
pub mod timeline;
pub mod watched;
pub mod week;
pub mod worker;
pub mod youth_screen;

#[cfg(feature = "egui")]
pub mod egui_window;

pub mod live_worker;
pub mod market;
pub mod played_league;
pub mod quick;
pub mod staff;
pub mod team_history;
