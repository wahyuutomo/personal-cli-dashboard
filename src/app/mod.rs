//! Application core and event loop (SWDD-006, SWREQ-011, SYSARCH-002).
//!
//! Owns: config, registry, widget instances, placements, focus, overlays (help, error banner),
//! `SharedData`, `Storage`, and the `Tui`. See SWDD-006 for the loop and key-routing order.

pub mod focus;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use chrono::NaiveDateTime;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Widget as _};

use crate::config::{self, Config, ConfigError, Direction, Node, SizeSpec};
use crate::data::SharedData;
use crate::event::AppEvent;
use crate::layout::{self, Placement};
use crate::paths::{self, Env};
use crate::storage::Storage;
use crate::terminal::Tui;
use crate::widget::{Action, Ctx, ExternalResult, InstanceId, KeyOutcome, MinSize, Registry, Widget};

use focus::{GlobalAction, focus_action, global_action, is_force_quit, neighbour};

const USAGE: &str = "usage: cli-dashboard [--config <path>]";
const TICK: Duration = Duration::from_secs(1);

/// Command-line arguments.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Args {
    /// `--config <path>`
    pub config: Option<PathBuf>,
}

impl Args {
    /// Accepts `--config <path>` and `--config=<path>`. Anything else is an error message
    /// that includes a one-line usage string.
    pub fn parse_from(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut out = Args::default();
        let mut it = args.into_iter();
        while let Some(arg) = it.next() {
            if arg == "--config" {
                match it.next() {
                    Some(path) => out.config = Some(PathBuf::from(path)),
                    None => return Err(format!("--config needs a path\n{USAGE}")),
                }
            } else if let Some(path) = arg.strip_prefix("--config=") {
                out.config = Some(PathBuf::from(path));
            } else {
                return Err(format!("unknown argument {arg:?}\n{USAGE}"));
            }
        }
        Ok(out)
    }
}

/// Widgets built from a config, in `InstanceId` order.
type Built = (Config, Vec<Box<dyn Widget>>);

/// Loads `path` and builds its widgets. Any failure, including a widget's option errors,
/// makes the whole config invalid.
fn load_and_build(registry: &Registry, path: &Path) -> Result<Built, Vec<ConfigError>> {
    let config = config::load(path, &registry.names())?;
    build_widgets(registry, config, path)
}

fn build_widgets(registry: &Registry, config: Config, path: &Path) -> Result<Built, Vec<ConfigError>> {
    let mut widgets = Vec::new();
    let mut errors = Vec::new();
    for node in config.layout.widgets() {
        let Node::Widget {
            widget_type,
            options,
            line,
            ..
        } = node
        else {
            continue;
        };
        let error = |message: String| ConfigError {
            path: path.to_path_buf(),
            line: Some(*line),
            message,
        };
        match registry.get(widget_type) {
            None => errors.push(error(format!("{widget_type}: unknown widget type"))),
            Some(ctor) => match ctor(options) {
                Ok(w) => widgets.push(w),
                Err(e) => errors.push(error(format!("{widget_type}: {e}"))),
            },
        }
    }
    if errors.is_empty() {
        Ok((config, widgets))
    } else {
        Err(errors)
    }
}

/// The application state, driven by events and drawn into a `Frame`. No terminal access.
pub struct App {
    registry: Registry,
    config_path: PathBuf,
    config: Config,
    widgets: Vec<Box<dyn Widget>>,
    placements: Vec<Placement>,
    focus: usize,
    help_open: bool,
    banner: Vec<ConfigError>,
    data: SharedData,
    storage: Storage,
    size: (u16, u16),
    quit: bool,
    /// The widget that asked for the external program now running.
    pending_external: Option<usize>,
}

impl App {
    /// Startup steps 2 to 5 of SWDD-006: writes the default config if missing, loads it (falling
    /// back to the built-in default on errors, which go to the banner), builds and starts the widgets.
    pub fn new(
        registry: Registry,
        config_path: PathBuf,
        env: Env,
        data_dir: PathBuf,
        size: (u16, u16),
        now: NaiveDateTime,
    ) -> Self {
        let mut banner = Vec::new();
        if let Err(e) = config::write_default_if_missing(&config_path) {
            banner.push(ConfigError {
                path: config_path.clone(),
                line: None,
                message: format!("cannot write default config: {e}"),
            });
        }
        let built = load_and_build(&registry, &config_path).or_else(|errors| {
            banner.extend(errors);
            build_widgets(&registry, config::default_config(), Path::new("<default config>"))
        });
        let (config, widgets) = built.unwrap_or_else(|errors| {
            banner.extend(errors);
            let empty = Node::Container {
                size: SizeSpec::Fraction(1),
                direction: Direction::Rows,
                children: Vec::new(),
                line: 1,
            };
            (Config { layout: empty }, Vec::new())
        });

        let mut app = App {
            registry,
            config_path,
            config,
            widgets,
            placements: Vec::new(),
            focus: 0,
            help_open: false,
            banner,
            data: SharedData::new(),
            storage: Storage::new(data_dir, env),
            size,
            quit: false,
            pending_external: None,
        };
        app.start_widgets(now);
        app.recompute_placements();
        app
    }

    pub fn should_quit(&self) -> bool {
        self.quit
    }

    fn start_widgets(&mut self, now: NaiveDateTime) {
        for (i, w) in self.widgets.iter_mut().enumerate() {
            let mut ctx = Ctx::new(InstanceId(i), now, &mut self.data, &self.storage);
            w.start(&mut ctx);
        }
    }

    /// Rows at the top of the screen taken by the config error banner (0 or 1).
    fn banner_rows(&self) -> u16 {
        u16::from(!self.banner.is_empty())
    }

    /// The layout fills the screen below the banner, so the banner never hides widget titles.
    fn recompute_placements(&mut self) {
        let rows = self.banner_rows().min(self.size.1);
        let area = Rect::new(0, rows, self.size.0, self.size.1 - rows);
        self.placements = layout::compute(&self.config.layout, area);
    }

    fn required(&self) -> MinSize {
        let mins: Vec<MinSize> = self.widgets.iter().map(|w| layout::outer_min(w.min_size())).collect();
        layout::required_size(&self.config.layout, &mins)
    }

    fn too_small(&self) -> bool {
        let need = self.required();
        self.size.0 < need.width || self.size.1 < need.height.saturating_add(self.banner_rows())
    }

    /// Handles one event. Returns an `Action` for the loop to carry out (a widget asked for it).
    pub fn handle_event(&mut self, ev: AppEvent, now: NaiveDateTime) -> Option<Action> {
        match ev {
            AppEvent::Key(key) => return self.route_key(key, now),
            AppEvent::Resize { width, height } => {
                self.size = (width, height);
                self.recompute_placements();
            }
            AppEvent::Tick => {
                for (i, w) in self.widgets.iter_mut().enumerate() {
                    let mut ctx = Ctx::new(InstanceId(i), now, &mut self.data, &self.storage);
                    w.tick(&mut ctx);
                }
            }
            AppEvent::Terminate => self.quit = true,
        }
        None
    }

    /// Key routing order of SWDD-005.
    fn route_key(&mut self, key: crate::event::Key, now: NaiveDateTime) -> Option<Action> {
        if is_force_quit(key) {
            self.quit = true;
            return None;
        }
        if self.help_open {
            self.help_open = false;
            return None;
        }
        let focus = self.focus.min(self.widgets.len().saturating_sub(1));
        let has_widget = focus < self.widgets.len();
        if has_widget && self.widgets[focus].capturing_input() {
            return self.widget_key(focus, key, now).1;
        }
        if let Some(action) = focus_action(key) {
            self.apply(action, now);
            return None;
        }
        if has_widget {
            let (outcome, action) = self.widget_key(focus, key, now);
            if outcome != KeyOutcome::NotUsed {
                return action;
            }
        }
        if let Some(action) = global_action(key) {
            self.apply(action, now);
        }
        None
    }

    /// Gives `key` to widget `i`. Returns the outcome kind and any action it asked for.
    fn widget_key(&mut self, i: usize, key: crate::event::Key, now: NaiveDateTime) -> (KeyOutcome, Option<Action>) {
        let mut ctx = Ctx::new(InstanceId(i), now, &mut self.data, &self.storage);
        match self.widgets[i].handle_key(key, &mut ctx) {
            KeyOutcome::Action(a) => {
                self.pending_external = Some(i);
                (KeyOutcome::Used, Some(a))
            }
            other => (other, None),
        }
    }

    fn apply(&mut self, action: GlobalAction, now: NaiveDateTime) {
        let n = self.widgets.len();
        match action {
            GlobalAction::Quit => self.quit = true,
            GlobalAction::Reload => self.reload(now),
            GlobalAction::ToggleHelp => self.help_open = !self.help_open,
            GlobalAction::DismissBanner => {
                self.banner.clear();
                self.recompute_placements();
            }
            GlobalAction::FocusNext if n > 0 => self.focus = (self.focus + 1) % n,
            GlobalAction::FocusPrev if n > 0 => self.focus = (self.focus + n - 1) % n,
            GlobalAction::Focus(dir) => {
                let rects: Vec<Rect> = self.placements.iter().map(|p| p.area).collect();
                if let Some(i) = neighbour(&rects, self.focus, dir) {
                    self.focus = i;
                }
            }
            GlobalAction::FocusNext | GlobalAction::FocusPrev => {}
        }
    }

    /// Ctrl-R: all or nothing (SWDD-006).
    fn reload(&mut self, now: NaiveDateTime) {
        match load_and_build(&self.registry, &self.config_path) {
            Err(errors) => {
                self.banner = errors;
                self.recompute_placements();
            }
            Ok((config, widgets)) => {
                self.data.clear();
                self.config = config;
                self.widgets = widgets;
                self.banner.clear();
                self.pending_external = None;
                if self.focus >= self.widgets.len() {
                    self.focus = 0;
                }
                self.start_widgets(now);
                self.recompute_placements();
            }
        }
    }

    /// Reports how an external program ended to the widget that asked for it.
    pub fn external_finished(&mut self, result: ExternalResult, now: NaiveDateTime) {
        if let Some(i) = self.pending_external.take().filter(|&i| i < self.widgets.len()) {
            let mut ctx = Ctx::new(InstanceId(i), now, &mut self.data, &self.storage);
            self.widgets[i].external_finished(result, &mut ctx);
        }
    }

    /// Draws everything. Also adopts the frame's size as the current one.
    pub fn render(&mut self, frame: &mut Frame, now: NaiveDateTime) {
        let area = frame.area();
        if (area.width, area.height) != self.size {
            self.size = (area.width, area.height);
            self.recompute_placements();
        }
        let buf = frame.buffer_mut();
        if self.too_small() {
            Clear.render(area, buf);
            let need = self.required();
            let text = format!(
                "Terminal too small: {}x{}, need {}x{}",
                area.width, area.height, need.width, need.height
            );
            centred(buf, area, &text, Style::default());
        } else {
            self.render_widgets(buf, now);
        }
        self.render_banner(buf, area);
        if self.help_open {
            self.render_help(buf, area);
        }
    }

    fn render_widgets(&mut self, buf: &mut Buffer, now: NaiveDateTime) {
        for p in &self.placements {
            let i = p.instance.0;
            let focused = i == self.focus;
            let widget = &mut self.widgets[i];
            let attention = widget.attention() > 0;
            let border = match (attention, focused) {
                (true, true) => Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                (true, false) => Style::default().fg(Color::Red),
                (false, true) => Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                (false, false) => Style::default(),
            };
            let block = Block::default()
                .borders(Borders::ALL)
                .border_style(border)
                .title(widget.title());
            let inner = block.inner(p.area);
            block.render(p.area, buf);
            let min = widget.min_size();
            if inner.width < min.width || inner.height < min.height {
                centred(buf, inner, "too small", Style::default());
            } else {
                let ctx = Ctx::new(p.instance, now, &mut self.data, &self.storage);
                widget.draw(inner, buf, focused, &ctx);
            }
        }
    }

    fn render_banner(&self, buf: &mut Buffer, area: Rect) {
        let Some(first) = self.banner.first() else {
            return;
        };
        if area.width == 0 || area.height == 0 {
            return;
        }
        let more = match self.banner.len() - 1 {
            0 => String::new(),
            n => format!(" (+{n} more)"),
        };
        let (head, tail) = ("Config error: ", format!("{more} \u{2014} Esc to dismiss"));
        // Shorten the error itself, never the hint at the end.
        let room = (area.width as usize).saturating_sub(head.chars().count() + tail.chars().count());
        let mut first = first.to_string();
        if first.chars().count() > room {
            first = first.chars().take(room.saturating_sub(1)).collect::<String>() + "\u{2026}";
        }
        let text = format!("{head}{first}{tail}");
        let row = Rect::new(area.x, area.y, area.width, 1);
        let style = Style::default().fg(Color::White).bg(Color::Red);
        Clear.render(row, buf);
        Paragraph::new(text).style(style).render(row, buf);
    }

    fn render_help(&self, buf: &mut Buffer, area: Rect) {
        let mut lines: Vec<String> = [
            ("Tab / Shift-Tab", "next / previous widget"),
            ("Alt+h/j/k/l", "focus left / down / up / right"),
            ("Ctrl-R", "reload config"),
            ("?", "toggle this help"),
            ("q", "quit"),
        ]
        .iter()
        .map(|(k, a)| format!("{k:<16}{a}"))
        .collect();
        if let Some(w) = self.widgets.get(self.focus) {
            lines.push(String::new());
            lines.extend(w.key_help().iter().map(|h| format!("{:<16}{}", h.keys, h.action)));
        }
        let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16 + 4;
        let height = lines.len() as u16 + 2;
        let width = width.min(area.width);
        let height = height.min(area.height);
        let popup = Rect::new(
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
            width,
            height,
        );
        Clear.render(popup, buf);
        let block = Block::default().borders(Borders::ALL).title("Help");
        let inner = block.inner(popup);
        block.render(popup, buf);
        Paragraph::new(lines.into_iter().map(Line::from).collect::<Vec<_>>()).render(inner, buf);
    }
}

/// One line of text centred in `area`.
fn centred(buf: &mut Buffer, area: Rect, text: &str, style: Style) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let row = Rect::new(area.x, area.y + (area.height - 1) / 2, area.width, 1);
    Paragraph::new(text.to_string())
        .alignment(Alignment::Center)
        .style(style)
        .render(row, buf);
}

/// Runs the dashboard until the user quits or a termination signal arrives.
pub fn run(args: Args) -> anyhow::Result<()> {
    let env = Env::from_process();
    let config_path = paths::config_file(&env, args.config.as_deref());
    let data_dir = paths::data_dir(&env);
    let now = || chrono::Local::now().naive_local();

    let mut tui = Tui::enter()?;
    let mut app = App::new(Registry::builtin(), config_path, env, data_dir, tui.size()?, now());
    let mut next_tick = Instant::now() + TICK;
    let mut dirty = true;

    while !app.should_quit() {
        if dirty {
            let t = now();
            tui.draw(|frame| app.render(frame, t))?;
            dirty = false;
        }
        let timeout = next_tick.saturating_duration_since(Instant::now());
        let t = now();
        if let Some(ev) = tui.next_event(timeout)? {
            dirty = true;
            if let Some(Action::RunExternal(cmd)) = app.handle_event(ev, t) {
                let result = tui.run_external(&cmd);
                app.external_finished(result, now());
            }
        }
        if Instant::now() >= next_tick {
            next_tick = Instant::now() + TICK;
            app.handle_event(AppEvent::Tick, t);
            // Time-based styling may have changed.
            dirty = true;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{Key, KeyCode};
    use crate::widget::{ExternalCommand, KeyHelp};
    use chrono::NaiveDate;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use std::cell::RefCell;

    fn a(v: &[&str]) -> Result<Args, String> {
        Args::parse_from(v.iter().map(|s| s.to_string()))
    }

    #[test]
    fn args() {
        assert_eq!(a(&[]), Ok(Args { config: None }));
        assert_eq!(
            a(&["--config", "/a.toml"]),
            Ok(Args {
                config: Some("/a.toml".into())
            })
        );
        assert_eq!(
            a(&["--config=/a.toml"]),
            Ok(Args {
                config: Some("/a.toml".into())
            })
        );
        assert!(a(&["--config"]).is_err());
        assert!(a(&["--bogus"]).unwrap_err().contains("--config"));
    }

    thread_local! {
        static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    fn log(s: impl Into<String>) {
        LOG.with(|l| l.borrow_mut().push(s.into()));
    }

    fn take_log() -> Vec<String> {
        LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))
    }

    /// 'i' starts capturing, Esc stops. 'e' asks for an external program. Other keys are
    /// used while capturing and ignored otherwise.
    struct Fake {
        title: &'static str,
        capturing: bool,
        attention: usize,
    }

    static HELP: &[KeyHelp] = &[KeyHelp {
        keys: "i",
        action: "fake insert",
    }];

    impl Widget for Fake {
        fn title(&self) -> String {
            self.title.to_string()
        }
        fn start(&mut self, ctx: &mut Ctx) {
            log(format!("start {} {}", self.title, ctx.instance().0));
        }
        fn draw(&mut self, area: Rect, buf: &mut Buffer, focused: bool, _ctx: &Ctx) {
            let text = if focused { "focused" } else { "idle" };
            Paragraph::new(text).render(area, buf);
        }
        fn handle_key(&mut self, key: Key, _ctx: &mut Ctx) -> KeyOutcome {
            match key.code {
                KeyCode::Esc if self.capturing => {
                    self.capturing = false;
                    KeyOutcome::Used
                }
                _ if self.capturing => KeyOutcome::Used,
                KeyCode::Char('i') => {
                    self.capturing = true;
                    KeyOutcome::Used
                }
                KeyCode::Char('e') => KeyOutcome::Action(Action::RunExternal(ExternalCommand {
                    program: "true".into(),
                    args: vec![],
                })),
                _ => KeyOutcome::NotUsed,
            }
        }
        fn capturing_input(&self) -> bool {
            self.capturing
        }
        fn attention(&self) -> usize {
            self.attention
        }
        fn tick(&mut self, _ctx: &mut Ctx) {
            log(format!("tick {}", self.title));
        }
        fn external_finished(&mut self, _result: ExternalResult, _ctx: &mut Ctx) {
            log(format!("external_finished {}", self.title));
        }
        fn min_size(&self) -> MinSize {
            MinSize {
                width: 5,
                height: if self.title == "Notes" { 2 } else { 1 },
            }
        }
        fn key_help(&self) -> &'static [KeyHelp] {
            HELP
        }
    }

    fn fake(title: &'static str) -> Box<dyn Widget> {
        Box::new(Fake {
            title,
            capturing: false,
            attention: 0,
        })
    }

    fn todos(_: &toml::Table) -> Result<Box<dyn Widget>, crate::widget::OptionsError> {
        Ok(fake("Todos"))
    }
    fn urgent_todos(_: &toml::Table) -> Result<Box<dyn Widget>, crate::widget::OptionsError> {
        Ok(Box::new(Fake {
            title: "Todos",
            capturing: false,
            attention: 2,
        }))
    }
    fn calendar(t: &toml::Table) -> Result<Box<dyn Widget>, crate::widget::OptionsError> {
        if t.contains_key("bad") {
            return Err(crate::widget::OptionsError::new("bad", "unknown option"));
        }
        Ok(fake("Calendar"))
    }
    fn notes(_: &toml::Table) -> Result<Box<dyn Widget>, crate::widget::OptionsError> {
        Ok(fake("Notes"))
    }

    fn registry() -> Registry {
        let mut r = Registry::empty();
        r.register("todos", todos);
        r.register("calendar", calendar);
        r.register("notes", notes);
        r
    }

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 13)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap()
    }

    struct Fixture {
        _dir: tempfile::TempDir,
        config: PathBuf,
        app: App,
    }

    fn fixture_with(config_text: Option<&str>, size: (u16, u16)) -> Fixture {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("cfg").join("config.toml");
        if let Some(text) = config_text {
            std::fs::create_dir_all(config.parent().unwrap()).unwrap();
            std::fs::write(&config, text).unwrap();
        }
        let env = Env {
            home: dir.path().to_path_buf(),
            xdg_config_home: None,
            xdg_data_home: None,
        };
        let app = App::new(registry(), config.clone(), env, dir.path().join("data"), size, now());
        Fixture { _dir: dir, config, app }
    }

    fn fixture() -> Fixture {
        fixture_with(None, (100, 30))
    }

    fn draw(app: &mut App, w: u16, h: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| app.render(f, now())).unwrap();
        let buf = term.backend().buffer().clone();
        (0..h)
            .map(|y| (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn key(app: &mut App, k: Key) -> Option<Action> {
        app.handle_event(AppEvent::Key(k), now())
    }

    #[test]
    fn default_layout_draws_three_bordered_widgets() {
        let mut f = fixture();
        assert!(f.config.exists(), "default config is written on first launch");
        assert!(f.app.banner.is_empty());
        assert_eq!(take_log(), vec!["start Todos 0", "start Calendar 1", "start Notes 2"]);
        let text = draw(&mut f.app, 100, 30);
        for title in ["Todos", "Calendar", "Notes"] {
            assert!(text.contains(title), "missing {title}:\n{text}");
        }
        assert_eq!(text.matches('\u{250c}').count(), 3, "three top-left corners:\n{text}");
        assert!(text.contains("focused") && text.contains("idle"));
    }

    #[test]
    fn focused_border_is_cyan_and_bold() {
        let mut f = fixture();
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        term.draw(|fr| f.app.render(fr, now())).unwrap();
        let buf = term.backend().buffer();
        let focused = &buf[(0, 0)];
        assert_eq!(focused.fg, Color::Cyan);
        assert!(focused.modifier.contains(Modifier::BOLD));
        let other = &buf[(40, 0)];
        assert_ne!(other.fg, Color::Cyan);
    }

    #[test]
    fn attention_widget_gets_red_border() {
        let dir = tempfile::tempdir().unwrap();
        let env = Env {
            home: dir.path().to_path_buf(),
            xdg_config_home: None,
            xdg_data_home: None,
        };
        let mut r = Registry::empty();
        r.register("todos", urgent_todos);
        r.register("calendar", calendar);
        r.register("notes", notes);
        let config = dir.path().join("cfg").join("config.toml");
        let mut app = App::new(r, config, env, dir.path().join("data"), (100, 30), now());
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        term.draw(|fr| app.render(fr, now())).unwrap();
        let buf = term.backend().buffer();
        // Todos is focused and needs attention: red and bold.
        let focused = &buf[(0, 0)];
        assert_eq!(focused.fg, Color::Red);
        assert!(focused.modifier.contains(Modifier::BOLD));
        // Calendar is idle, so its border is not red.
        let other = &buf[(40, 0)];
        assert_ne!(other.fg, Color::Red);
        assert_ne!(other.fg, Color::Cyan);
    }

    #[test]
    fn tab_cycles_focus_and_wraps() {
        let mut f = fixture();
        for expected in [1, 2, 0] {
            key(&mut f.app, Key::new(KeyCode::Tab));
            assert_eq!(f.app.focus, expected);
        }
        key(&mut f.app, Key::new(KeyCode::BackTab));
        assert_eq!(f.app.focus, 2);
        key(&mut f.app, Key::new(KeyCode::BackTab));
        assert_eq!(f.app.focus, 1);
    }

    #[test]
    fn alt_keys_move_focus_spatially() {
        let mut f = fixture();
        key(&mut f.app, Key::alt(KeyCode::Char('l')));
        assert_eq!(f.app.focus, 2);
        key(&mut f.app, Key::alt(KeyCode::Char('k')));
        assert_eq!(f.app.focus, 1);
        key(&mut f.app, Key::alt(KeyCode::Char('h')));
        assert_eq!(f.app.focus, 0);
    }

    #[test]
    fn q_quits_and_ctrl_c_quits() {
        let mut f = fixture();
        key(&mut f.app, Key::char('x'));
        assert!(!f.app.should_quit());
        key(&mut f.app, Key::char('q'));
        assert!(f.app.should_quit());
        let mut f = fixture();
        key(&mut f.app, Key::ctrl('c'));
        assert!(f.app.should_quit());
        let mut f = fixture();
        f.app.handle_event(AppEvent::Terminate, now());
        assert!(f.app.should_quit());
    }

    #[test]
    fn capturing_widget_gets_q_but_ctrl_c_still_quits() {
        let mut f = fixture();
        key(&mut f.app, Key::char('i'));
        assert!(f.app.widgets[0].capturing_input());
        key(&mut f.app, Key::char('q'));
        key(&mut f.app, Key::new(KeyCode::Tab));
        key(&mut f.app, Key::char('?'));
        assert!(!f.app.should_quit());
        assert_eq!(f.app.focus, 0, "Tab goes to the widget while it captures");
        assert!(!f.app.help_open);
        key(&mut f.app, Key::ctrl('c'));
        assert!(f.app.should_quit());
    }

    #[test]
    fn help_overlay_takes_next_key() {
        let mut f = fixture();
        key(&mut f.app, Key::char('?'));
        let text = draw(&mut f.app, 100, 30);
        assert!(text.contains("Help") && text.contains("fake insert") && text.contains("Ctrl-R"));
        key(&mut f.app, Key::char('q'));
        assert!(!f.app.should_quit(), "the key that closes help is used up");
        assert!(!f.app.help_open);
        key(&mut f.app, Key::char('?'));
        key(&mut f.app, Key::ctrl('c'));
        assert!(f.app.should_quit(), "Ctrl-C beats the help overlay");
    }

    #[test]
    fn external_action_is_returned_and_result_goes_to_asking_widget() {
        let mut f = fixture();
        key(&mut f.app, Key::new(KeyCode::Tab));
        take_log();
        let action = key(&mut f.app, Key::char('e'));
        assert!(matches!(action, Some(Action::RunExternal(_))));
        f.app.external_finished(
            ExternalResult::Exited {
                success: true,
                code: Some(0),
            },
            now(),
        );
        assert_eq!(take_log(), vec!["external_finished Calendar"]);
    }

    #[test]
    fn tick_reaches_every_widget_and_resize_updates_placements() {
        let mut f = fixture();
        take_log();
        f.app.handle_event(AppEvent::Tick, now());
        assert_eq!(take_log(), vec!["tick Todos", "tick Calendar", "tick Notes"]);
        f.app.handle_event(AppEvent::Resize { width: 50, height: 20 }, now());
        assert_eq!(f.app.placements[0].area, Rect::new(0, 0, 20, 20));
    }

    #[test]
    fn invalid_reload_keeps_layout_and_shows_banner_until_esc() {
        let mut f = fixture();
        std::fs::write(&f.config, "[layout\nbroken").unwrap();
        key(&mut f.app, Key::ctrl('r'));
        assert!(!f.app.banner.is_empty());
        assert_eq!(f.app.widgets.len(), 3);
        let text = draw(&mut f.app, 100, 30);
        assert!(text.lines().next().unwrap().starts_with("Config error: "), "{text}");
        assert!(text.lines().next().unwrap().contains("Esc to dismiss"));
        assert!(text.contains("Notes"), "{text}");
        key(&mut f.app, Key::new(KeyCode::Esc));
        assert!(f.app.banner.is_empty());
        assert!(!draw(&mut f.app, 100, 30).contains("Config error"));
    }

    #[test]
    fn banner_pushes_layout_down_and_back() {
        let mut f = fixture();
        draw(&mut f.app, 100, 30);
        assert_eq!(f.app.placements[0].area, Rect::new(0, 0, 40, 30));
        std::fs::write(&f.config, "[layout\nbroken").unwrap();
        key(&mut f.app, Key::ctrl('r'));
        let text = draw(&mut f.app, 100, 30);
        assert_eq!(f.app.placements[0].area, Rect::new(0, 1, 40, 29));
        let rows: Vec<&str> = text.lines().collect();
        assert!(rows[0].starts_with("Config error: "), "{text}");
        assert!(
            rows[1].contains("Todos") && rows[1].contains("Calendar"),
            "titles hidden: {text}"
        );
        key(&mut f.app, Key::new(KeyCode::Esc));
        assert_eq!(f.app.placements[0].area, Rect::new(0, 0, 40, 30));
        assert!(draw(&mut f.app, 100, 30).lines().next().unwrap().contains("Todos"));
    }

    #[test]
    fn banner_row_counts_towards_required_size() {
        let text = "[layout]\nwidget = \"weather\"\n";
        let mut f = fixture_with(Some(text), (100, 30));
        assert!(!f.app.banner.is_empty());
        let need = f.app.required();
        f.app.handle_event(
            AppEvent::Resize {
                width: need.width,
                height: need.height,
            },
            now(),
        );
        assert!(f.app.too_small(), "banner row must be counted");
        f.app.handle_event(
            AppEvent::Resize {
                width: need.width,
                height: need.height + 1,
            },
            now(),
        );
        assert!(!f.app.too_small());
    }

    #[test]
    fn widget_option_error_is_reported_at_its_line() {
        let text = "[layout]\ndirection = \"rows\"\n[[layout.children]]\nwidget = \"todos\"\n\
                    [[layout.children]]\nwidget = \"calendar\"\n[layout.children.options]\nbad = 1\n";
        let f = fixture_with(Some(text), (100, 30));
        assert_eq!(f.app.banner.len(), 1);
        assert_eq!(f.app.banner[0].line, Some(5));
        assert!(f.app.banner[0].message.starts_with("calendar: "));
        // Fell back to the default layout.
        assert_eq!(f.app.widgets.len(), 3);
    }

    #[test]
    fn valid_reload_swaps_layout_and_keeps_or_resets_focus() {
        let mut f = fixture();
        key(&mut f.app, Key::new(KeyCode::Tab));
        key(&mut f.app, Key::new(KeyCode::Tab));
        assert_eq!(f.app.focus, 2);
        std::fs::write(
            &f.config,
            "[layout]\ndirection = \"rows\"\n[[layout.children]]\nwidget = \"todos\"\n",
        )
        .unwrap();
        take_log();
        key(&mut f.app, Key::ctrl('r'));
        assert_eq!(f.app.widgets.len(), 1);
        assert_eq!(f.app.focus, 0);
        assert_eq!(take_log(), vec!["start Todos 0"]);
        assert!(f.app.banner.is_empty());
    }

    #[test]
    fn small_terminal_shows_notice() {
        let mut f = fixture();
        let text = draw(&mut f.app, 40, 5);
        assert!(text.contains("Terminal too small: 40x5, need 14x7"), "{text}");
        assert!(!text.contains("Todos"));
    }

    #[test]
    fn small_widget_area_shows_too_small() {
        let text = "[layout]\ndirection = \"rows\"\n[[layout.children]]\nwidget = \"todos\"\n\
                    [[layout.children]]\nsize = 3\nwidget = \"notes\"\n";
        let mut f = fixture_with(Some(text), (100, 30));
        let out = draw(&mut f.app, 100, 30);
        assert!(!out.contains("Terminal too small"), "{out}");
        assert!(out.contains("too small"), "{out}");
        assert!(out.contains("idle") || out.contains("focused"));
    }
}
