#![recursion_limit = "256"]
//! [designed] Desktop feasibility controller; original evidence in docs/desktop-feasibility.md.
pub mod application;
pub mod asking;
pub mod campaign_match;
pub mod cashflow;
pub mod contract_screen;
pub mod controller;
pub mod cups;
pub mod editor;
pub mod history;
pub mod market_screen;
pub mod match_view;
pub mod new_game;
#[cfg(any(feature = "software", feature = "egui"))]
mod observation;
pub mod original_screen;
pub mod other_teams;
pub mod player_panel;
pub mod player_screen;
pub mod remembered;
#[cfg(feature = "raster")]
pub mod render;
pub mod scout_screen;
#[cfg(feature = "software")]
pub mod software;
pub mod squad_screen;
pub mod staff_screen;
pub mod statistics;
pub mod teams_screen;
pub mod timeline;
pub mod watched;
pub mod week;
pub mod week_boxes;
pub mod week_pages;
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
