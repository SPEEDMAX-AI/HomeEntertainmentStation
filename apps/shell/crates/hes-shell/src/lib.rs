//! `hes-shell`: the TV shell for v0.1. Everything in this crate is the pure model the GPUI window
//! draws - the screen, where focus may go, the D5 key table, the D10 theme tokens and scrim, the
//! D6 plugin view tree - plus the structured timing lines QA measures acceptance with.
//!
//! The shell only talks to `hes-client` (and through it `hes-proto`); it never reads the database,
//! scans a folder or decides playability (HUB-RUNTIME §5).

pub mod appearance;
pub mod detail;
pub mod failure;
pub mod focus;
pub mod hold;
pub mod home;
pub mod keymap;
pub mod lock;
pub mod menu;
pub mod motion;
pub mod playback;
pub mod plugin_view;
pub mod plan;
pub mod poster;
pub mod search;
pub mod settings;
pub mod sound;
pub mod timeline;
pub mod text_fit;
pub mod top_bar;
pub mod wall;
