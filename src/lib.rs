//! CLI Dashboard: a terminal productivity dashboard built from replaceable widgets.
//!
//! The design lives in `specs/` (Sara knowledge tree). SWDD-001 maps every module below to its
//! spec items and says which work package owns it. Types marked "contract" are shared between
//! work packages: change them only together with SWDD-002 and every caller.

pub mod app;
pub mod config;
pub mod data;
pub mod event;
pub mod layout;
pub mod paths;
pub mod storage;
pub mod terminal;
pub mod ui;
pub mod widget;
pub mod widgets;
