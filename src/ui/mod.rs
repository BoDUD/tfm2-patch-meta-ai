//! Everything on screen: the draft-screen overlay (`draft_screen`), champion names in the
//! game's language (`names`) and the UI explorer that writes the live node tree to a file
//! (`explore`).
//!
//! UI paths are dot-separated node ids from the root of the loaded layout (the ban/pick screen
//! is `main`, its grid `main.champions.contents`). The game rebuilds parts of its screens on
//! its own, so every node this mod adds is checked for every few frames and put back when it
//! is gone, and nothing assumes a node exists without asking.

pub mod live;
pub mod balance_view;
pub mod draft_screen;
pub mod lineup_screen;
pub mod explore;
pub mod item_spec;
pub mod item_view;
pub mod news_scroll;
pub mod patch_items;
pub mod names;
pub mod page;
pub mod panel;
pub mod tactics_screen;

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::history::Role;
use crate::perf::{time, Part};

use mod_api_stable::{ClientSceneKindV1, InputEventKindV1, StableClient, UiEventKindV1};

/// The UI calls the overlay needs (the game's client context, or a test double).
pub trait Ui {
    fn exists(&self, path: &str) -> bool;
    fn children(&self, path: &str) -> Vec<String>;
    fn text(&self, path: &str) -> Option<String>;
    fn visible(&self, path: &str) -> Option<bool>;
    fn runner(&self, path: &str) -> Option<String>;
    fn rect(&self, path: &str) -> Option<(f32, f32, f32, f32)>;
    fn state(&self, path: &str) -> Option<String>;
    fn spawn(&mut self, parent: &str, source: &str) -> bool;
    fn set_properties(&mut self, path: &str, source: &str) -> bool;
    fn set_text(&mut self, path: &str, text: &str) -> bool;
    fn remove(&mut self, path: &str) -> bool;
    fn set_visible(&mut self, path: &str, visible: bool) -> bool;
    /// Keys pressed this frame (engine key names, e.g. "F9").
    fn keys_pressed(&self) -> Vec<String>;
    /// The management screen's tab ("Home", "Squad", ...), when on it.
    fn main_tab(&self) -> Option<String> {
        None
    }
    /// Clicks on `path` are queued for [`take_clicks`]. The game keeps handlers by path and may
    /// deliver one click twice; the queue is deduplicated per frame, so that does no harm.
    fn on_click(&mut self, _path: &str) -> bool {
        false
    }
    /// Fills an image node with a champion's face.
    fn set_champion_icon(&mut self, _path: &str, _champion: &str, _size: f32) -> bool {
        false
    }
    /// The game has a text under this reference (`#asset/...?key`).
    fn has_text(&self, _reference: &str) -> bool {
        false
    }
}

static CLICKS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The paths clicked since the last call, each once.
pub fn take_clicks() -> Vec<String> {
    let mut list = std::mem::take(&mut *CLICKS.lock().unwrap_or_else(PoisonError::into_inner));
    let mut seen = std::collections::HashSet::new();
    list.retain(|p| seen.insert(p.clone()));
    list
}

fn push_click(path: String) {
    CLICKS.lock().unwrap_or_else(PoisonError::into_inner).push(path);
}

impl Ui for StableClient<'_> {
    fn exists(&self, path: &str) -> bool {
        self.ui_exists(path)
    }
    fn children(&self, path: &str) -> Vec<String> {
        self.ui_child_names(path)
    }
    fn text(&self, path: &str) -> Option<String> {
        self.ui_text(path)
    }
    fn visible(&self, path: &str) -> Option<bool> {
        self.ui_visible(path)
    }
    fn runner(&self, path: &str) -> Option<String> {
        self.ui_runner_name(path)
    }
    fn rect(&self, path: &str) -> Option<(f32, f32, f32, f32)> {
        self.ui_node_rect(path)
    }
    fn state(&self, path: &str) -> Option<String> {
        self.ui_state_json(path)
    }
    fn spawn(&mut self, parent: &str, source: &str) -> bool {
        self.ui_spawn_source(parent, source)
    }
    fn set_properties(&mut self, path: &str, source: &str) -> bool {
        self.ui_set_properties(path, source)
    }
    fn set_text(&mut self, path: &str, text: &str) -> bool {
        self.ui_set_text(path, text)
    }
    fn remove(&mut self, path: &str) -> bool {
        self.ui_remove_node(path)
    }
    fn set_visible(&mut self, path: &str, visible: bool) -> bool {
        self.ui_set_visible(path, visible)
    }
    fn keys_pressed(&self) -> Vec<String> {
        self.input_events()
            .into_iter()
            .filter(|e| e.kind == Some(InputEventKindV1::KeyPressed))
            .map(|e| e.key)
            .collect()
    }
    fn main_tab(&self) -> Option<String> {
        self.client_main_tab()
    }
    fn on_click(&mut self, path: &str) -> bool {
        let owned = path.to_string();
        self.ui_register_path_events(path, move |ctx| {
            // a click (or a host that does not say which event); not hovers or node removal
            if matches!(ctx.ui_current_event().and_then(|e| e.kind), None | Some(UiEventKindV1::Click)) {
                push_click(owned.clone());
            }
        })
    }
    fn set_champion_icon(&mut self, path: &str, champion: &str, size: f32) -> bool {
        self.ui_set_champion_icon(path, champion, size, size, 2.0)
    }
    fn has_text(&self, reference: &str) -> bool {
        self.i18n(reference).is_some_and(|t| !t.is_empty() && !t.starts_with('#'))
    }
}

/// What a screen element gets every frame.
pub struct Frame<'a> {
    pub frame: u64,
    pub snapshot: Option<&'a crate::shared::Snapshot>,
    pub context: &'a Context,
    /// The team to scout ([`team_key`]).
    pub opponent: Option<&'a str>,
    /// The screen and management tab (another one closes pages opened on this one).
    pub screen: &'a str,
    /// This frame's clicks (see [`take_clicks`]).
    pub clicks: &'a [String],
    /// Keys pressed this frame.
    pub keys: &'a [String],
}

/// What the screens need from the save (set by the client when a save is read).
#[derive(Clone, Debug, Default)]
pub struct Context {
    pub team_name: String,
    pub champions: Vec<String>,
    /// (English display name, champion id).
    pub english: Vec<(String, String)>,
    /// Each team's players and their lanes (newest match), by team name in lower case.
    pub rosters: HashMap<String, Vec<(u32, Option<Role>)>>,
    /// Team names as the game writes them, by lower-case name.
    pub team_labels: HashMap<String, String>,
    /// Each team's most played champions lately: (champion id, games, wins), most first.
    pub team_picks: HashMap<String, Vec<(String, u32, u32)>>,
    /// The matches those lists count, per team.
    pub team_matches: HashMap<String, u32>,
    pub athletes: HashMap<u32, String>,
    /// The player's opponent in their newest competition match (lower case).
    pub last_opponent: Option<String>,
    pub backtest: Option<crate::meta::Backtest>,
    /// The player's athletes (recent line-ups and last starting five).
    pub squad: Vec<u32>,
    /// The team's strategy as set now: (setting, option).
    pub current_strategy: Vec<(String, String)>,
}

/// Athletes the screens want to know more about (their records are read by the client, a few
/// per frame), and what is known.
static WANTED: Mutex<Vec<u32>> = Mutex::new(Vec::new());
static INFOS: Mutex<Option<HashMap<u32, crate::plan::AthleteInfo>>> = Mutex::new(None);

/// Asks for these athletes' records.
pub fn want_athletes(ids: &[u32]) {
    let known = INFOS.lock().unwrap_or_else(PoisonError::into_inner);
    let mut wanted = WANTED.lock().unwrap_or_else(PoisonError::into_inner);
    for id in ids {
        if known.as_ref().is_none_or(|k| !k.contains_key(id)) && !wanted.contains(id) {
            wanted.push(*id);
        }
    }
}

/// The athletes asked for since the last call.
pub fn take_wanted() -> Vec<u32> {
    std::mem::take(&mut *WANTED.lock().unwrap_or_else(PoisonError::into_inner))
}

/// An athlete's record was read.
pub fn learn_athlete(id: u32, info: crate::plan::AthleteInfo) {
    INFOS.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(HashMap::new).insert(id, info);
}

/// What is known about athletes.
pub fn athlete_infos() -> HashMap<u32, crate::plan::AthleteInfo> {
    INFOS.lock().unwrap_or_else(PoisonError::into_inner).clone().unwrap_or_default()
}

#[derive(Default)]
struct State {
    frame: u64,
    explorer: explore::Explorer,
    names: names::NameBook,
    draft: draft_screen::DraftScreen,
    panel: panel::Panel,
    page: page::MetaPage,
    tactics: tactics_screen::TacticsScreen,
    lineup: lineup_screen::LineupScreen,
    balance: balance_view::BalanceView,
    items: item_view::ItemView,
    patch_items: patch_items::PatchItems,
    news: news_scroll::NewsScroll,
    /// 比赛画面上的实时胜率（2.15.0）
    live: live::LiveView,
    context: Context,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn lock() -> MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// After every rebuild: names to match, the player's team and every team's players.
pub fn set_context(context: Context) {
    let mut guard = lock();
    let st = guard.get_or_insert_with(State::default);
    for (label, id) in &context.english {
        st.names.learn(label, id);
    }
    for id in &context.champions {
        st.names.learn(id, id);
        st.names.learn(&names::name_ref(id), id);
    }
    st.context = context;
}

/// Another save was opened in the game: what the screens learned about the old one (its
/// athletes, the last draft) is forgotten; the context comes again with the next rebuild.
pub fn forget_save() {
    if let Some(st) = lock().as_mut() {
        st.draft.last_picks = None;
        st.draft.enemy_team = None;
        st.context = Context::default();
    }
    *INFOS.lock().unwrap_or_else(PoisonError::into_inner) = None;
    WANTED.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// The save was closed.
pub fn reset() {
    crate::draft::set_live(false);
    *lock() = None;
    *INFOS.lock().unwrap_or_else(PoisonError::into_inner) = None;
    WANTED.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// One frame of everything on screen (a save is open).
pub fn tick(ui: &mut impl Ui, scene: Option<ClientSceneKindV1>, cfg: &crate::config::Config) {
    let mut guard = lock();
    let st = guard.get_or_insert_with(State::default);
    st.frame += 1;
    let frame = st.frame;
    let keys = ui.keys_pressed();
    // 2.15.6：嚎哭深渊生涯里界面上的建议都按不分路的那份模型算，选人格下面的位置标签不画，换位也不用跟
    let aram = crate::compat::aram();
    let snapshot = crate::shared::get_for_match();
    time(Part::Explore, || st.explorer.tick(ui, frame, cfg.explore, &format!("{scene:?}"), &keys));
    // 这一帧的点击：选人界面的换位也要看（2.14.5），所以先取
    let clicks = take_clicks();
    if cfg.draft_overlay {
        let view = draft_screen::View {
            team_name: &st.context.team_name,
            rosters: &st.context.rosters,
            team_picks: &st.context.team_picks,
            team_matches: &st.context.team_matches,
            grid_values: cfg.grid_values,
            lane_tags: cfg.lane_tags && !aram,
            panel_opacity: cfg.panel_opacity,
        };
        time(Part::Draft, || {
            // 换位阶段跟着玩家的点击记谁坐哪（2.14.5）
            if !aram {
                st.draft.follow_swaps(ui, &clicks);
            }
            st.draft.tick(ui, frame, snapshot.as_ref(), &st.names, &view)
        });
    } else {
        crate::draft::set_live(ui.exists(draft_screen::GRID));
    }
    let opponent = st.draft.enemy_team.clone().or_else(|| st.context.last_opponent.clone());
    let screen = format!("{scene:?}/{}", ui.main_tab().unwrap_or_default());
    let f = Frame {
        frame,
        snapshot: snapshot.as_deref(),
        context: &st.context,
        opponent: opponent.as_deref(),
        screen: &screen,
        clicks: &clicks,
        keys: &keys,
    };
    time(Part::Panel, || st.panel.tick(ui, &f));
    if cfg.draft_overlay {
        let team = st.draft.last_picks.as_ref().map(|(ally, _)| ally.as_slice());
        time(Part::Draft, || st.tactics.tick(ui, frame, snapshot.as_deref(), team));
        time(Part::Draft, || st.lineup.tick(ui, frame, snapshot.as_deref()));
    }
    if cfg.meta_page {
        time(Part::Page, || st.page.tick(ui, &f));
    }
    // the stat panels with the balance patches on (2.8.0)
    if cfg.balance {
        let view = crate::balance::view();
        time(Part::Page, || st.balance.tick(ui, &st.names, view.as_deref()));
    }
    // the 4+6 item pages with the item balance on (2.12.1)
    if cfg.balance && cfg.item_balance {
        let (catalog, power) = (crate::items::catalog(), crate::balance::item_view());
        time(Part::Page, || st.items.tick(ui, catalog.as_deref(), power.as_deref()));
        // and the item changes in the patch history (2.12.2)
        time(Part::Page, || st.patch_items.tick(ui, catalog.as_deref(), &st.names, &crate::balance::round_of_patch));
    }
    // 收件箱里电竞大脑的长新闻能往下滚（2.14.4）
    time(Part::Page, || st.news.tick(ui, &clicks));
    // 比赛画面上的实时胜率（2.15.0）；赛后的 MVP 高光回放（游戏 0.8.0 的新画面）是回放片段，不画（2.16.0）
    let live_on = cfg.live_win_chance && scene != Some(ClientSceneKindV1::MvpHighlight);
    time(Part::Page, || st.live.tick(ui, frame, live_on));
}

/// A team name as a key: lower case, without the league rank the ban/pick screen appends
/// ("Samsung Galaxy #1") or stray line breaks.
pub fn team_key(name: &str) -> String {
    let clean: String = name.chars().filter(|c| *c != '\r' && *c != '\n').collect();
    let mut key = clean.trim();
    if let Some(at) = key.rfind(" #") {
        if key[at + 2..].chars().all(|c| c.is_ascii_digit()) && at + 2 < key.len() {
            key = key[..at].trim_end();
        }
    }
    key.to_lowercase()
}

/// 屏幕上的队名（[`team_key`] 过的）是不是这支队（也是 [`team_key`] 过的）。国际赛的队名后面跟着赛区
/// （「Invictus Gaming 中国」，2.16.2）：队名后面隔着空格还有字也算
pub fn same_team(screen: &str, team: &str) -> bool {
    !team.is_empty() && (screen == team || screen.strip_prefix(team).is_some_and(|rest| rest.starts_with(char::is_whitespace)))
}

/// Text for a `.ui` string literal.
pub fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `#rrggbbaa` for a `.ui` colour.
pub fn color(rgba: u32) -> String {
    format!("#{rgba:08x}")
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// A UI tree in memory: nodes by path, with text / visibility / state, and every spawn.
    #[derive(Default)]
    pub struct FakeUi {
        pub nodes: BTreeMap<String, Node>,
        pub spawned: Vec<(String, String)>,
        pub keys: Vec<String>,
        pub handlers: Vec<String>,
        pub icons: BTreeMap<String, String>,
        pub texts: Vec<String>,
        /// Every reference under this prefix exists (a merged text document).
        pub text_prefix: Option<String>,
    }

    impl FakeUi {
        /// The player clicks a node: every handler registered on it runs (twice when it was
        /// registered twice, as the game does).
        pub fn click(&self, path: &str) {
            for p in &self.handlers {
                if p == path && self.nodes.contains_key(path) {
                    push_click(p.clone());
                }
            }
        }
    }

    #[derive(Default, Clone)]
    pub struct Node {
        pub text: Option<String>,
        pub visible: bool,
        pub runner: String,
        pub state: Option<String>,
        pub rect: (f32, f32, f32, f32),
        pub props: Vec<String>,
    }

    impl FakeUi {
        pub fn add(&mut self, path: &str, runner: &str) -> &mut Node {
            self.nodes.entry(path.to_string()).or_insert(Node { visible: true, runner: runner.into(), ..Default::default() })
        }
    }

    /// The `#id` of every node in `.ui` source, with its parent path.
    fn ids(source: &str, parent: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut stack: Vec<String> = vec![parent.to_string()];
        let mut chars = source.char_indices().peekable();
        let mut token = String::new();
        let mut pending: Option<String> = None;
        let mut first = true;
        while let Some((_, c)) = chars.next() {
            match c {
                '{' => {
                    let name = pending.take();
                    match name {
                        Some(n) => {
                            let path = format!("{}.{}", stack.last().unwrap(), n);
                            out.push(path.clone());
                            stack.push(path);
                        }
                        None => stack.push(stack.last().unwrap().clone()),
                    }
                    token.clear();
                }
                '}' => {
                    stack.pop();
                    token.clear();
                }
                '"' => {
                    for (_, d) in chars.by_ref() {
                        if d == '"' {
                            break;
                        }
                    }
                }
                ';' => token.clear(),
                c if c.is_whitespace() => {}
                c => {
                    token.push(c);
                    if let Some((_, ':')) = chars.peek() {
                        // `#name:runner` or the root `name:runner`
                        let name = token.trim_start_matches('#').to_string();
                        if token.starts_with('#') || first {
                            pending = Some(name);
                        }
                        first = false;
                    }
                }
            }
        }
        out
    }

    impl Ui for FakeUi {
        fn exists(&self, path: &str) -> bool {
            self.nodes.contains_key(path)
        }
        fn children(&self, path: &str) -> Vec<String> {
            let prefix = if path.is_empty() { String::new() } else { format!("{path}.") };
            self.nodes
                .keys()
                .filter_map(|k| k.strip_prefix(&prefix))
                .filter(|rest| !rest.is_empty() && !rest.contains('.'))
                .map(str::to_string)
                .collect()
        }
        fn text(&self, path: &str) -> Option<String> {
            self.nodes.get(path)?.text.clone()
        }
        fn visible(&self, path: &str) -> Option<bool> {
            Some(self.nodes.get(path)?.visible)
        }
        fn runner(&self, path: &str) -> Option<String> {
            Some(self.nodes.get(path)?.runner.clone())
        }
        fn rect(&self, path: &str) -> Option<(f32, f32, f32, f32)> {
            Some(self.nodes.get(path)?.rect)
        }
        fn state(&self, path: &str) -> Option<String> {
            self.nodes.get(path)?.state.clone()
        }
        fn spawn(&mut self, parent: &str, source: &str) -> bool {
            if !self.nodes.contains_key(parent) {
                return false;
            }
            for path in ids(source, parent) {
                self.add(&path, "spawned");
            }
            self.spawned.push((parent.to_string(), source.to_string()));
            true
        }
        fn set_properties(&mut self, path: &str, source: &str) -> bool {
            match self.nodes.get_mut(path) {
                Some(n) => {
                    n.props.push(source.to_string());
                    true
                }
                None => false,
            }
        }
        fn set_text(&mut self, path: &str, text: &str) -> bool {
            match self.nodes.get_mut(path) {
                Some(n) => {
                    n.text = Some(text.to_string());
                    true
                }
                None => false,
            }
        }
        fn remove(&mut self, path: &str) -> bool {
            let prefix = format!("{path}.");
            let before = self.nodes.len();
            self.nodes.retain(|k, _| k != path && !k.starts_with(&prefix));
            before != self.nodes.len()
        }
        fn set_visible(&mut self, path: &str, visible: bool) -> bool {
            match self.nodes.get_mut(path) {
                Some(n) => {
                    n.visible = visible;
                    true
                }
                None => false,
            }
        }
        fn keys_pressed(&self) -> Vec<String> {
            self.keys.clone()
        }
        fn on_click(&mut self, path: &str) -> bool {
            self.handlers.push(path.to_string());
            true
        }
        fn set_champion_icon(&mut self, path: &str, champion: &str, size: f32) -> bool {
            if !self.nodes.contains_key(path) || size <= 0.0 {
                return false;
            }
            self.icons.insert(path.to_string(), champion.to_string());
            true
        }
        fn has_text(&self, reference: &str) -> bool {
            self.texts.iter().any(|t| t == reference)
                || self.text_prefix.as_ref().is_some_and(|p| reference.starts_with(p.as_str()))
        }
    }

    #[test]
    fn team_keys() {
        assert_eq!(team_key("Samsung Galaxy #1"), "samsung galaxy");
        assert_eq!(team_key("Jin Air Green Wings\r #10"), "jin air green wings");
        assert_eq!(team_key(" T1 "), "t1");
        assert_eq!(team_key("Team #Blue"), "team #blue");
        // 国际赛：队名后面跟着赛区（2.16.2）
        assert!(same_team(&team_key("Invictus Gaming 中国"), "invictus gaming"));
        assert!(same_team(&team_key("Fukuoka SoftBank  日本"), "fukuoka softbank"));
        assert!(same_team("t1", "t1") && !same_team("t1 academy", "t") && !same_team("rivals", ""));
    }

    #[test]
    fn spawned_source_creates_its_nodes() {
        let mut ui = FakeUi::default();
        ui.add("main", "match_ui");
        assert!(ui.spawn("main", r#"pma:empty { #bar:color { #text:label { text: "a{b"; } } #tag:label { } }"#));
        assert!(ui.exists("main.pma.bar.text") && ui.exists("main.pma.tag"));
        assert_eq!(ui.children("main.pma"), ["bar", "tag"]);
        assert!(ui.remove("main.pma") && !ui.exists("main.pma.bar"));
        assert_eq!(quote("say \"hi\""), "\"say \\\"hi\\\"\"");
        assert_eq!(color(0x5b73ffff), "#5b73ffff");
    }
}
