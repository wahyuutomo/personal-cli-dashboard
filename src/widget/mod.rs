//! The widget contract (SWDD-002, SWREQ-001, SYSARCH-006).
//!
//! Every widget implements [`Widget`]. A widget only ever sees the area it was given, the
//! [`Ctx`] and key events. It never touches the terminal, the config file or another widget.
//!
//! The core draws each widget's border and title; `draw` gets the area inside the border, and
//! `min_size` describes that inner area.

pub mod registry;

pub use registry::{Constructor, OptionsError, Registry};

use chrono::{NaiveDate, NaiveDateTime};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use crate::data::{DatedItem, SharedData};
use crate::event::Key;
use crate::storage::Storage;

/// A widget instance's identity: its index among the layout's widgets in depth-first order
/// (SWDD-003). Stable until the next reload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstanceId(pub usize);

/// Smallest usable inner size (excluding the border the core draws).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MinSize {
    pub width: u16,
    pub height: u16,
}

/// One line of the help overlay, e.g. `KeyHelp { keys: "a", action: "Add todo" }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyHelp {
    pub keys: &'static str,
    pub action: &'static str,
}

/// A program for the core to run with the terminal handed over (SWDD-006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalCommand {
    pub program: String,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExternalResult {
    Exited { success: bool, code: Option<i32> },
    FailedToStart(String),
}

/// Something a widget asks the core to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    RunExternal(ExternalCommand),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyOutcome {
    /// The widget handled the key.
    Used,
    /// The core may try global bindings.
    NotUsed,
    /// The widget handled the key and asks the core for an action. After `RunExternal`, the
    /// core calls `external_finished` on the same widget.
    Action(Action),
}

/// What a widget can reach. Built by the core for each call.
pub struct Ctx<'a> {
    instance: InstanceId,
    now: NaiveDateTime,
    data: &'a mut SharedData,
    storage: &'a Storage,
}

impl<'a> Ctx<'a> {
    pub fn new(instance: InstanceId, now: NaiveDateTime, data: &'a mut SharedData, storage: &'a Storage) -> Self {
        Self {
            instance,
            now,
            data,
            storage,
        }
    }

    pub fn instance(&self) -> InstanceId {
        self.instance
    }

    /// Local wall-clock time. Widgets must not read the system clock themselves.
    pub fn now(&self) -> NaiveDateTime {
        self.now
    }

    pub fn today(&self) -> NaiveDate {
        self.now.date()
    }

    pub fn storage(&self) -> &Storage {
        self.storage
    }

    pub fn data(&self) -> &SharedData {
        self.data
    }

    /// Replaces this widget's published dated items.
    pub fn publish_dated(&mut self, items: Vec<DatedItem>) {
        self.data.publish_dated(self.instance, items);
    }
}

/// The widget interface. Contract.
///
/// Call order: constructor (from [`Registry`]) → `start` → any mix of `draw`, `handle_key`,
/// `tick`, `external_finished`. On reload, the instance is dropped and a new one is built.
/// No method may panic on bad data or I/O errors: show the error inside the widget instead.
pub trait Widget {
    /// Text for the border title, e.g. `"Todos (3/7)"`.
    fn title(&self) -> String;

    /// Called once after construction: load files and publish shared data.
    fn start(&mut self, ctx: &mut Ctx);

    /// Draw into `area` (inside the border). `area` is at least `min_size`; otherwise the core
    /// draws a "too small" notice and does not call this.
    fn draw(&mut self, area: Rect, buf: &mut Buffer, focused: bool, ctx: &Ctx);

    fn handle_key(&mut self, key: Key, ctx: &mut Ctx) -> KeyOutcome;

    /// True while a text input or confirmation is open: the widget then gets every key except
    /// Ctrl-C (SWDD-005).
    fn capturing_input(&self) -> bool {
        false
    }

    /// Called every second: check files for outside changes, notice date changes.
    fn tick(&mut self, _ctx: &mut Ctx) {}

    /// Called after an `Action::RunExternal` this widget asked for has finished.
    fn external_finished(&mut self, _result: ExternalResult, _ctx: &mut Ctx) {}

    /// How many things need the user now (e.g. due timed todos). The core draws the border red
    /// while this is above 0 (SWDD-006). Must be cheap: called on every draw. Never a sound.
    fn attention(&self) -> usize {
        0
    }

    fn min_size(&self) -> MinSize;

    /// Widget-specific keys for the help overlay.
    fn key_help(&self) -> &'static [KeyHelp];
}
