//! The item balance (2.9.0, `item_balance`; the user, 2026-11-13: 「那可以加一个46的装备平衡补丁吧」 → 「完整版补丁」):
//! balance patches for the items of alele's "4+6" pack (`alele_runes_and_items` + `alele_equipment_selection`), made
//! with the champions' rounds ([`crate::balance`]).
//!
//! - **What the pack does** (read from its files and a match's buffs, 2026-11-11..13): its items' numbers are built
//!   into its DLL. A champion holding an item carries a permanent buff named `item_owned_<mod id>_<key>_<8 hex>` with
//!   the item's numbers (the key cut so the name fits a buff's 64 bytes: 20 characters for `alele_runes_and_items`).
//!   `item-catalog.json` in its folder lists every item (key, name, tier, kind, numbers under `packageValues.stats`,
//!   named as the buff's fields), and `ai-tail-builds.json` in the equipment mod's folder - what its selector
//!   publishes for the game - every hero's build: six item slots, a `specified` one naming its item.
//! - **Who builds what** ([`Builds`]): a hero's specified tier-5 equipment in the published builds. The heroes of the
//!   user's packs have all six specified; the game's own heroes, none (the pack picks theirs in the match).
//! - **In a match** ([`corrections`]): an item at p percent of power (the round's
//!   [`crate::balance::Round::item_power`]) gives its holder a second permanent buff, `patch_meta_ai_item_<n>`, with
//!   p percent of each number of the item's buff - -10 takes a tenth of each away. Numbers only: an item's own
//!   effects (Rapid Firecannon's range, Guardian Angel's revive ...) stay as they are, and the numbers a buff can only
//!   add (penetration, tenacity ...: unsigned fields) are never taken away.
//! - **The tooltips** stay the pack's own: they show an item's numbers before the patch (the patch notes give both).
//! - **The notes' icons** (2.11.0; the user, 2026-11-17: 「装备补丁能不能把图片也补进去 现在单纯只有文字」): the
//!   catalog names each item's icon (`icon`, a frame of the game's item icon sheet, which the pack replaces with its
//!   own); the item news draws it in front of the item's name, the way the game's texts draw its stat icons
//!   (`<i#sheet:frame>`, [`icon_text`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::SystemTime;

use mod_api_stable::BuffV1;
use serde::Deserialize;
use serde_json::Value;

use crate::diag;

/// The item pack (its catalog) and the equipment mod (the published builds): the official ones.
pub const ITEMS_MOD: &str = "alele_runes_and_items";
pub const BUILDS_MOD: &str = "alele_equipment_selection";
/// 游戏 0.8.0 用的 4+6 是另装的两个包，各有各的文件夹和数据（12-03 装的叫 *_beta，12-09 起叫 *_080）。按这个顺序找生效的那一版
/// （2.16.0；用户：「好像46的装备补丁图标的显示也出现问题了」——0.8.0 上官方版挂不上去，0.8.0 版又没启用，4+6 整个没生效）
pub const ITEMS_MODS: [&str; 3] = ["alele_runes_and_items_080", "alele_runes_and_items_beta", ITEMS_MOD];
pub const BUILDS_MODS: [&str; 3] = ["alele_equipment_selection_080", "alele_equipment_selection_beta", BUILDS_MOD];

/// 正在生效的 4+6 装备包（None：没有，不做装备平衡、不画它的图标）
pub fn items_mod() -> Option<&'static str> {
    active(&ITEMS_MODS)
}

/// 正在生效的 4+6 选择器（发布出装路线的那个）
pub fn builds_mod() -> Option<&'static str> {
    active(&BUILDS_MODS)
}

/// mods.json 里启用的那一版；官方版不支持游戏 0.8.0（4+6 作者的说明，游戏日志里是 `unsupported PE build`），0.8.0 上只启用
/// 官方版等于没装——除非它这次启动真的跑起来了（2.16.2：12-10 起原名文件夹里装的是能在 0.8.0 跑的移植版，以前一律跳过，
/// 装备平衡就一直没出）。mods.json 读不到（测试）时：有文件夹的那一版
fn active(ids: &[&'static str; 3]) -> Option<&'static str> {
    active_with(ids, crate::compat::game_version(), crate::compat::get().enabled.as_deref(), started_here)
}

fn active_with(
    ids: &[&'static str; 3],
    game: Option<(u32, u32, u32)>,
    enabled: Option<&[String]>,
    started: impl Fn(&str) -> bool,
) -> Option<&'static str> {
    let official_runs = game.is_none_or(|v| v < (0, 8, 0));
    let usable = |id: &str| id != ids[2] || official_runs || started(id);
    match enabled {
        Some(enabled) => ids.iter().copied().filter(|id| enabled.iter().any(|e| e == id)).find(|id| usable(id)),
        None => ids.iter().copied().filter(|id| mod_folder(id).is_some_and(|p| p.is_dir())).find(|id| usable(id)),
    }
}

/// 4+6 的包每次启动都在自己文件夹里写 `equipment-startup-<进程号>.log`，起来了就有一行 `[startup] READY`。这个游戏进程的
/// 那份写了 READY，就是它这次真的在跑
fn started_here(id: &str) -> bool {
    let Some(dir) = mod_folder(id) else { return false };
    let ready = started_in(&dir, std::process::id());
    if ready {
        diag::log_once(&format!("items-started-{id}"), &format!("[items] {id} runs on this game (its startup log for this game says READY)"));
    }
    ready
}

fn started_in(dir: &Path, pid: u32) -> bool {
    std::fs::read_to_string(dir.join(format!("equipment-startup-{pid}.log"))).is_ok_and(|t| t.contains("[startup] READY"))
}
/// The pack's buff on an item's holder (`item_owned_<mod id>_<key>_<8 hex>`).
pub const OWNED: &str = "item_owned_";
/// This mod's buff that changes an item's numbers on its holder (`<prefix><n>`, n = the item's place in the catalog).
pub const CORRECTION: &str = "patch_meta_ai_item_";
/// The tier of finished items (the pack's `item_t5_...`; components are 1-4).
pub const FINISHED: u32 = 5;
/// The game's item icon sheet; the pack overrides it with its own, whose frames the catalog's `icon` names.
pub const ICON_SHEET: &str = "asset/base/aseprite_resources/ingame/item_icons_18x18";

/// An item's icon in a text, drawn the way the game's texts draw its stat icons (`<i#sheet:frame>`). Empty when the
/// item names no icon (or a name a text tag cannot hold).
pub fn icon_text(icon: &str) -> String {
    if icon_fits(icon) {
        format!("<i#{ICON_SHEET}:{icon}>")
    } else {
        String::new()
    }
}

/// 图标的帧名能不能直接写进界面（字母、数字、下划线、减号）
pub fn icon_fits(icon: &str) -> bool {
    !icon.is_empty() && icon.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// 选人界面的属性图标（4+6 的那张图集）：补丁里每行数值前面画它
pub const STAT_ICONS: &str = "asset/base/ui/banpick/champion_stat_icon";

/// 一个数值字段在 [`STAT_ICONS`] 里的帧，没有就是 None
pub fn stat_icon(field: &str) -> Option<&'static str> {
    Some(match field {
        "attack" => "ad_0",
        "magic_power" => "ap_0",
        "defence" => "armor_0",
        "hp" => "hp_0",
        "hp_regen" => "hp_regen_0",
        "attack_speed_mult" => "attack_speed_0",
        "skill_cooldown_mult" => "cdr_0",
        "crit_chance" => "crit_chance_0",
        "move_speed_mult" => "speed_0",
        "vamp" => "vamp_0",
        "defence_penetration" => "armor_pen_0",
        "magic_resistance_penetration" => "magic_pen_0",
        "toughness" => "tenacity_0",
        "range" => "range_0",
        _ => return None,
    })
}

/// 属性图标写成富文本（放在一行数值前面），没有图标就是空的
pub fn stat_icon_text(field: &str) -> String {
    stat_icon(field).map_or(String::new(), |f| format!("<i#{STAT_ICONS}:{f}>"))
}

macro_rules! stat_table {
    ($( ($field:ident, $signed:expr, $zh:expr, $en:expr) ),* $(,)?) => {
        /// The numbers an item's buff can carry: (field, signed - a buff can take it away -, Chinese and English label).
        pub const STATS: &[(&str, bool, &str, &str)] = &[ $( (stringify!($field), $signed, $zh, $en) ),* ];

        /// A buff's number `i` of [`STATS`].
        #[allow(unused_assignments)]
        pub fn get(b: &BuffV1, i: usize) -> i64 {
            let mut k = 0usize;
            $(
                if i == k {
                    return b.$field as i64;
                }
                k += 1;
            )*
            0
        }

        /// Sets a buff's number `i` of [`STATS`] (an unsigned one only to a positive value).
        #[allow(unused_assignments)]
        fn set(b: &mut BuffV1, i: usize, v: i64) {
            let mut k = 0usize;
            $(
                if i == k {
                    b.$field = v as _;
                    return;
                }
                k += 1;
            )*
        }
    };
}

stat_table! {
    (attack, true, "攻击力", "Attack"),
    (attack_mult, true, "攻击力加成", "Attack %"),
    (magic_power, true, "法术强度", "Magic power"),
    (magic_power_mult, true, "法术强度加成", "Magic power %"),
    (defence, true, "护甲", "Armor"),
    (defence_mult, true, "护甲加成", "Armor %"),
    (hp, true, "生命值", "Health"),
    (hp_regen, true, "生命回复", "Health regen"),
    (magic_resistance, true, "魔法抗性", "Magic resist"),
    (magic_resistance_mult, true, "魔法抗性加成", "Magic resist %"),
    (vamp, true, "生命偷取", "Life steal"),
    (hp_mult, true, "生命值加成", "Health %"),
    (move_speed_mult, true, "移动速度", "Move speed"),
    (attack_speed_mult, true, "攻击速度", "Attack speed"),
    (skill_cooldown_mult, true, "技能急速", "Skill haste"),
    (ult_cooldown_mult, true, "大招急速", "Ultimate haste"),
    (crit_chance, true, "暴击几率", "Crit chance"),
    (damage_reflect, false, "伤害反弹", "Damage reflect"),
    (damaged_amplify, false, "承受伤害加深", "Damage taken up"),
    (damaged_reduce, false, "伤害减免", "Damage reduction"),
    (defence_penetration, false, "护甲穿透", "Armor penetration"),
    (magic_resistance_penetration, false, "法术穿透", "Magic penetration"),
    (toughness, false, "韧性", "Tenacity"),
    (heal_reduce, false, "重伤", "Grievous wounds"),
    (range, false, "射程", "Range"),
    (base_attack_enemy_max_hp_damage, false, "普攻最大生命伤害", "On-hit max health damage"),
    (self_max_hp_damage, false, "自身最大生命伤害", "Own max health damage"),
    (skill_enemy_max_hp_damage, false, "技能最大生命伤害", "Skill max health damage"),
    (dot_amplify, false, "持续伤害加深", "Damage over time up"),
    (base_attack_damaged_reduce, false, "普攻伤害减免", "Attack damage reduction"),
    (skill_damaged_reduce, false, "技能伤害减免", "Skill damage reduction"),
}

/// The index in [`STATS`] of a field name.
pub fn stat_index(field: &str) -> Option<usize> {
    STATS.iter().position(|(name, ..)| *name == field)
}

/// The correction for an item at `pct` percent on a holder whose item buff is `owned`: `pct` percent of each of its
/// numbers (rounded; an unsigned number only when it goes up). Named `name`; permanent.
pub fn correction(owned: &BuffV1, pct: i32, name: &str) -> BuffV1 {
    let mut b = BuffV1::named(name);
    for (i, (_, signed, ..)) in STATS.iter().enumerate() {
        let v = get(owned, i);
        if v == 0 {
            continue;
        }
        let d = (v as f64 * f64::from(pct) / 100.0).round() as i64;
        if d == 0 || (!signed && d < 0) {
            continue;
        }
        set(&mut b, i, d);
    }
    b
}

/// Whether two buffs carry the same numbers ([`STATS`]).
pub fn same_numbers(a: &BuffV1, b: &BuffV1) -> bool {
    (0..STATS.len()).all(|i| get(a, i) == get(b, i))
}

/// Whether a buff carries no number at all.
pub fn no_numbers(b: &BuffV1) -> bool {
    (0..STATS.len()).all(|i| get(b, i) == 0)
}

// ===================== the pack's catalog =====================

/// One item of the pack.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub key: String,
    pub name: String,
    pub tier: u32,
    /// Equipment (else a rune or a part of the pack's own).
    pub equipment: bool,
    /// Its numbers: (index in [`STATS`], value).
    pub stats: Vec<(usize, f64)>,
    /// Its icon's frame in [`ICON_SHEET`] (empty: none named).
    pub icon: String,
}

impl Item {
    /// A finished item a build names (tier 5 equipment).
    pub fn finished(&self) -> bool {
        self.equipment && self.tier == FINISHED
    }
}

/// The pack's items, in the catalog's order (an item's place names its correction buff).
#[derive(Debug, Default)]
pub struct Catalog {
    pub mod_id: String,
    pub items: Vec<Item>,
    by_key: HashMap<String, usize>,
    /// Item buff names already looked up (the same name, the same item).
    names: Mutex<HashMap<String, Option<usize>>>,
}

#[derive(Deserialize)]
struct RawCatalog {
    #[serde(rename = "sourceModId", default)]
    source_mod_id: String,
    #[serde(default)]
    items: Vec<RawItem>,
}

#[derive(Deserialize)]
struct RawItem {
    #[serde(rename = "gameKey", default)]
    game_key: String,
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    tier: Option<Value>,
    #[serde(rename = "itemKind", default)]
    item_kind: String,
    #[serde(rename = "packageValues", default)]
    package_values: Option<RawValues>,
    #[serde(default)]
    icon: String,
}

#[derive(Deserialize, Default)]
struct RawValues {
    #[serde(default)]
    stats: Option<serde_json::Map<String, Value>>,
}

impl Catalog {
    /// The catalog's text read (None: not the pack's catalog).
    pub fn parse(text: &str) -> Option<Catalog> {
        let raw: RawCatalog = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
        let mut cat = Catalog { mod_id: if raw.source_mod_id.is_empty() { ITEMS_MOD.to_string() } else { raw.source_mod_id }, ..Catalog::default() };
        for it in raw.items {
            let key = if it.game_key.is_empty() { it.id } else { it.game_key };
            if key.is_empty() || cat.by_key.contains_key(&key) {
                continue;
            }
            let tier = it.tier.as_ref().and_then(|t| t.as_u64().or_else(|| t.as_str()?.trim_start_matches('t').parse().ok())).unwrap_or(0) as u32;
            let stats = it
                .package_values
                .and_then(|v| v.stats)
                .map(|m| m.iter().filter_map(|(k, v)| Some((stat_index(k)?, v.as_f64()?))).filter(|(_, v)| *v != 0.0).collect())
                .unwrap_or_default();
            cat.by_key.insert(key.clone(), cat.items.len());
            cat.items.push(Item { key, name: it.name, tier, equipment: it.item_kind == "equipment", stats, icon: it.icon });
        }
        (!cat.items.is_empty()).then_some(cat)
    }

    /// The item of a key, and its place.
    pub fn item(&self, key: &str) -> Option<(usize, &Item)> {
        let i = *self.by_key.get(key)?;
        Some((i, self.items.get(i)?))
    }

    /// Whether a match can tell this item from the others (2.9.0): its key cut as the pack cuts it in a buff's name
    /// (41 - the mod id's length characters: 20 for `alele_runes_and_items`) names it alone, or its numbers are its
    /// own among the items that share that cut. An item no match can tell apart gets no change (its notes would say
    /// what no match does).
    pub fn identifiable(&self, key: &str) -> bool {
        let Some((i, item)) = self.item(key) else { return false };
        let cut = 41usize.saturating_sub(self.mod_id.chars().count()).max(1);
        let stem: String = key.chars().take(cut).collect();
        let group: Vec<usize> = self.items.iter().enumerate().filter(|(_, x)| x.key.starts_with(&stem)).map(|(j, _)| j).collect();
        if group.len() <= 1 {
            return true;
        }
        let mine = rounded(&item.stats);
        group.iter().filter(|j| rounded(&self.items[**j].stats) == mine).count() == 1 && group.contains(&i)
    }

    /// Which item an item buff of the pack is (its place in the catalog): the key cut short in its name, and its
    /// numbers when that names several (four items share `item_t5_213456_0_0_1`). None: not an item of this pack, or
    /// not told apart.
    pub fn owned_item(&self, name: &str, buff: &BuffV1) -> Option<usize> {
        if let Some(found) = self.names.lock().unwrap_or_else(PoisonError::into_inner).get(name) {
            return *found;
        }
        let found = self.find_owned(name, buff);
        self.names.lock().unwrap_or_else(PoisonError::into_inner).insert(name.to_string(), found);
        found
    }

    fn find_owned(&self, name: &str, buff: &BuffV1) -> Option<usize> {
        // 0.8.0 版的装备表叫 alele_runes_and_items_080，可它的 DLL 在比赛里给持有者挂的 buff 还是官方的名字（2.16.0）
        let after = name.strip_prefix(OWNED)?;
        let rest = [self.mod_id.as_str(), ITEMS_MOD].iter().find_map(|id| after.strip_prefix(id)?.strip_prefix('_'))?;
        // `<key cut short>_<8 hex>`
        let (stem, hash) = rest.rsplit_once('_')?;
        if hash.len() != 8 || !hash.chars().all(|c| c.is_ascii_hexdigit()) || stem.is_empty() {
            return None;
        }
        let candidates: Vec<usize> = self.items.iter().enumerate().filter(|(_, it)| it.key.starts_with(stem)).map(|(i, _)| i).collect();
        match candidates.as_slice() {
            [] => None,
            [one] => Some(*one),
            many => {
                let same: Vec<usize> = many.iter().copied().filter(|i| self.items[*i].matches(buff)).collect();
                (same.len() == 1).then(|| same[0])
            }
        }
    }
}

/// An item's numbers rounded, in field order (to compare two items).
fn rounded(stats: &[(usize, f64)]) -> Vec<(usize, i64)> {
    let mut v: Vec<(usize, i64)> = stats.iter().map(|(i, x)| (*i, x.round() as i64)).filter(|(_, x)| *x != 0).collect();
    v.sort_unstable();
    v
}

impl Item {
    /// Whether a buff carries exactly this item's numbers.
    fn matches(&self, buff: &BuffV1) -> bool {
        let want: HashMap<usize, i64> = self.stats.iter().map(|(i, v)| (*i, v.round() as i64)).collect();
        (0..STATS.len()).all(|i| get(buff, i) == want.get(&i).copied().unwrap_or(0))
    }
}

/// The folder of another mod: next to this one, else in the game's own `mods` folder.
fn mod_folder(id: &str) -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(ITEMS_DIR_ENV) {
        return Some(PathBuf::from(dir).join(id));
    }
    let next = crate::paths::mod_dir().parent().map(|p| p.join(id));
    let game = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("mods").join(id)));
    [next, game].into_iter().flatten().find(|p| p.is_dir())
}

/// Tests point the mod at a folder holding the two packs' folders.
pub const ITEMS_DIR_ENV: &str = "PATCH_META_AI_ITEMS_DIR";

static CATALOG: LazyLock<Option<Arc<Catalog>>> = LazyLock::new(|| {
    let Some(id) = items_mod() else {
        diag::log(&format!(
            "[items] no 4+6 item pack is in use ({}; on game 0.8.0 the plain-named pack counts once its startup log for this game says READY): no item balance",
            match crate::compat::get().enabled.as_ref() {
                Some(e) => format!("enabled: {}", e.iter().filter(|m| m.starts_with("alele_")).cloned().collect::<Vec<_>>().join(", ")),
                None => "mods.json not readable".to_string(),
            }
        ));
        return None;
    };
    let path = mod_folder(id)?.join("item-catalog.json");
    let text = std::fs::read_to_string(&path).ok()?;
    let cat = Catalog::parse(&text);
    match &cat {
        Some(c) => diag::log(&format!(
            "[items] {}: {} items, {} finished equipment with numbers",
            path.display(),
            c.items.len(),
            c.items.iter().filter(|i| i.finished() && !i.stats.is_empty()).count()
        )),
        None => diag::log(&format!("[items] {} is not the 4+6 pack's catalog: no item balance", path.display())),
    }
    cat.map(Arc::new)
});

/// The pack's catalog (read once; None without the pack).
pub fn catalog() -> Option<Arc<Catalog>> {
    CATALOG.clone()
}

// ===================== the published builds =====================

/// Every hero's finished items in the published builds (their order kept, each once).
pub type Builds = HashMap<String, Vec<String>>;

#[derive(Deserialize)]
struct RawBuilds {
    #[serde(default)]
    heroes: HashMap<String, RawHero>,
}

#[derive(Deserialize)]
struct RawHero {
    #[serde(default)]
    slots: Vec<RawSlot>,
}

#[derive(Deserialize)]
struct RawSlot {
    #[serde(default)]
    mode: String,
    #[serde(default)]
    item: Option<RawRef>,
}

#[derive(Deserialize)]
struct RawRef {
    #[serde(default)]
    item_key: String,
}

/// The builds in `ai-tail-builds.json`: each hero's specified items that the catalog has as finished equipment.
pub fn parse_builds(bytes: &[u8], catalog: &Catalog) -> Option<Builds> {
    let raw: RawBuilds = serde_json::from_slice(bytes).ok()?;
    if raw.heroes.is_empty() {
        return None;
    }
    let mut out = Builds::new();
    for (hero, h) in raw.heroes {
        let mut keys: Vec<String> = Vec::new();
        for s in h.slots {
            let Some(key) = s.item.map(|r| r.item_key).filter(|k| !k.is_empty()) else { continue };
            if s.mode == "specified" && catalog.item(&key).is_some_and(|(_, it)| it.finished()) && !keys.contains(&key) {
                keys.push(key);
            }
        }
        if !keys.is_empty() {
            out.insert(hero, keys);
        }
    }
    Some(out)
}

/// The builds read last: the file's time and size, and what it held.
struct Read {
    stamp: (SystemTime, u64),
    builds: Arc<Builds>,
}

static BUILDS: Mutex<Option<Read>> = Mutex::new(None);
/// How often [`refresh`] looks at the file.
const REFRESH_EVERY: std::time::Duration = std::time::Duration::from_secs(20);
static READING: Mutex<bool> = Mutex::new(false);

fn builds_path() -> Option<PathBuf> {
    Some(mod_folder(builds_mod()?)?.join("ai-tail-builds.json"))
}

fn stamp(path: &Path) -> Option<(SystemTime, u64)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// The published builds read again in the background when the file changed (the selector publishes some tens of
/// megabytes after every edit and at every game start: never read on a frame). Cheap to call often.
pub fn refresh() {
    {
        static LOOKED: Mutex<Option<std::time::Instant>> = Mutex::new(None);
        let mut looked = LOOKED.lock().unwrap_or_else(PoisonError::into_inner);
        if looked.is_some_and(|t| t.elapsed() < REFRESH_EVERY) {
            return;
        }
        *looked = Some(std::time::Instant::now());
    }
    let (Some(path), Some(cat)) = (builds_path(), catalog()) else { return };
    let Some(now) = stamp(&path) else { return };
    if BUILDS.lock().unwrap_or_else(PoisonError::into_inner).as_ref().is_some_and(|r| r.stamp == now) {
        return;
    }
    {
        let mut reading = READING.lock().unwrap_or_else(PoisonError::into_inner);
        if *reading {
            return;
        }
        *reading = true;
    }
    let spawned = std::thread::Builder::new().name("pma-item-builds".into()).spawn(move || {
        let started = std::time::Instant::now();
        let read = std::fs::read(&path).ok().and_then(|b| parse_builds(&b, &cat));
        match read {
            Some(builds) => {
                diag::log(&format!(
                    "[items] builds read: {} heroes with finished items ({} ms)",
                    builds.len(),
                    started.elapsed().as_millis()
                ));
                *BUILDS.lock().unwrap_or_else(PoisonError::into_inner) = Some(Read { stamp: now, builds: Arc::new(builds) });
            }
            None => diag::log_once("items-builds-unreadable", &format!("[items] {} not readable as the 4+6 builds", path.display())),
        }
        *READING.lock().unwrap_or_else(PoisonError::into_inner) = false;
    });
    if spawned.is_err() {
        *READING.lock().unwrap_or_else(PoisonError::into_inner) = false;
    }
}

/// The builds as last read (None: not read yet, or no pack).
pub fn builds() -> Option<Arc<Builds>> {
    BUILDS.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|r| Arc::clone(&r.builds))
}

/// What a round needs to change items: each hero's finished items, and those items' names.
#[derive(Clone, Debug, Default)]
pub struct Inputs {
    pub builds: Arc<Builds>,
    pub names: BTreeMap<String, String>,
}

/// 一件装备的数值改不改得动：至少有一个能加能减的（[`STATS`] 里 signed 的）
pub fn changeable(item: &Item) -> bool {
    item.stats.iter().any(|(i, _)| STATS[*i].1)
}

/// The inputs from the builds and the catalog (None: either missing).
pub fn inputs() -> Option<Inputs> {
    let (builds, cat) = (builds()?, catalog()?);
    let used: HashSet<&String> = builds.values().flatten().collect();
    // 改得动的才算（2.14.2）：至少有一个能加能减的数值。「不朽之路」一个数值都没有、「灵能使之靴」只有只能加的，
    // 以前也会被挑中，补丁里写了 +20% 其实什么都没变
    let names = used
        .into_iter()
        .filter(|k| cat.identifiable(k))
        .filter_map(|k| cat.item(k).filter(|(_, item)| changeable(item)).map(|(_, item)| (k.clone(), item.name.clone())))
        .collect();
    Some(Inputs { builds, names })
}

// ===================== in the matches =====================

/// The corrections a holder should carry: for each of its item buffs (`owned`: name and buff) whose item has a
/// power in `power` (percent), [`correction`] named after the item's place. One per item.
pub fn corrections(catalog: &Catalog, owned: &[(String, BuffV1)], power: &BTreeMap<String, i32>) -> Vec<BuffV1> {
    let mut out: Vec<BuffV1> = Vec::new();
    for (name, buff) in owned {
        let Some(i) = catalog.owned_item(name, buff) else { continue };
        let Some(item) = catalog.items.get(i) else { continue };
        let Some(&p) = power.get(&item.key).filter(|p| **p != 0) else { continue };
        let c = correction(buff, p, &format!("{CORRECTION}{i}"));
        if !no_numbers(&c) && !out.iter().any(|o| o.name() == c.name()) {
            out.push(c);
        }
    }
    out
}

// ===================== the notes =====================

/// One of an item's numbers in the notes: (label, before, after).
pub type Line = (String, String, String);

/// One of an item's numbers `v` as its holders play with it at `p` percent of power: the correction buff's rule
/// ([`correction`]: `p` percent of it, rounded; an unsigned number only up). The notes ([`lines`]) and the item pages
/// (`ui::item_view`, 2.12.1) show it.
pub fn at(v: f64, p: i32, signed: bool) -> f64 {
    let d = (v * f64::from(p) / 100.0).round();
    if !signed && d < 0.0 {
        v
    } else {
        v + d
    }
}

/// An item's numbers before and after a change (`before` -> `after` percent of power), as the notes give them:
/// (label, from, to) for each number that moves - an unsigned one only while it is above the item's own.
pub fn lines(item: &Item, before: i32, after: i32, chinese: bool) -> Vec<Line> {
    field_lines(item, before, after, chinese).into_iter().map(|(_, label, from, to)| (label, from, to)).collect()
}

/// [`lines`] 带上数值的字段名（找属性图标用，[`stat_icon`]）：(字段, 名字, 改前, 改后)
pub fn field_lines(item: &Item, before: i32, after: i32, chinese: bool) -> Vec<(&'static str, String, String, String)> {
    let mut out = Vec::new();
    for (i, v) in &item.stats {
        let (field, signed, zh, en) = STATS[*i];
        let (from, to) = (at(*v, before, signed), at(*v, after, signed));
        if (from - to).abs() < 0.5 {
            continue;
        }
        out.push((field, (if chinese { zh } else { en }).to_string(), crate::balance::number(from), crate::balance::number(to)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pack_in_use_is_the_enabled_one_that_runs_on_this_game() {
        let _serial = crate::tests::serial();
        let enabled = |ids: &[&str]| {
            crate::compat::set(crate::compat::Others { enabled: Some(ids.iter().map(|s| s.to_string()).collect()) });
        };
        crate::compat::set_game_version((0, 8, 0));
        enabled(&["patch_meta_ai", "alele_equipment_selection"]);
        assert_eq!((items_mod(), builds_mod()), (None, None), "the official pack on 0.8.0 does not run");
        enabled(&["alele_runes_and_items_080", "alele_equipment_selection_080"]);
        assert_eq!((items_mod(), builds_mod()), (Some("alele_runes_and_items_080"), Some("alele_equipment_selection_080")));
        crate::compat::set_game_version((0, 7, 3));
        enabled(&["alele_runes_and_items", "alele_equipment_selection"]);
        assert_eq!((items_mod(), builds_mod()), (Some(ITEMS_MOD), Some(BUILDS_MOD)));
        enabled(&[]);
        assert_eq!(items_mod(), None);
        crate::compat::set(crate::compat::Others::default());
    }

    #[test]
    fn the_plain_named_pack_counts_on_080_once_it_started_here() {
        // 2.16.2：12-10 起原名文件夹里是能在 0.8.0 跑的移植版，这次启动写了 READY 就算
        let on = |ids: &[&str]| -> Vec<String> { ids.iter().map(|s| s.to_string()).collect() };
        let plain = on(&[ITEMS_MOD, BUILDS_MOD]);
        let v080 = Some((0, 8, 0));
        assert_eq!(active_with(&ITEMS_MODS, v080, Some(&plain), |_| false), None, "not started: the official pack that does not run");
        assert_eq!(active_with(&ITEMS_MODS, v080, Some(&plain), |id| id == ITEMS_MOD), Some(ITEMS_MOD));
        assert_eq!(active_with(&BUILDS_MODS, v080, Some(&plain), |id| id == BUILDS_MOD), Some(BUILDS_MOD));
        assert_eq!(active_with(&ITEMS_MODS, Some((0, 7, 3)), Some(&plain), |_| false), Some(ITEMS_MOD), "before 0.8.0 it always runs");
        let both = on(&["alele_runes_and_items_080", ITEMS_MOD]);
        assert_eq!(active_with(&ITEMS_MODS, v080, Some(&both), |_| true), Some("alele_runes_and_items_080"), "the 0.8.0 pack first");
        // 启动日志：这个进程的、写了 READY 的才算
        let dir = std::env::temp_dir().join(format!("pma_items_started_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("equipment-startup-4242.log");
        std::fs::write(&log, "1 pid=4242 [entry] BEGIN component=main abi=13\n").unwrap();
        assert!(!started_in(&dir, 4242), "not ready yet");
        std::fs::write(&log, "1 pid=4242 [entry] BEGIN component=main abi=13\n2 pid=4242 [startup] READY startup diagnostics closed\n").unwrap();
        assert!(started_in(&dir, 4242));
        assert!(!started_in(&dir, 4243), "another game's start");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_080_pack_s_items_are_told_by_the_official_buff_name_too() {
        let cat = Catalog {
            mod_id: "alele_runes_and_items_080".into(),
            items: vec![Item { key: "item_t5_abc".into(), name: "x".into(), tier: 5, equipment: true, stats: vec![], icon: String::new() }],
            ..Catalog::default()
        };
        assert_eq!(cat.owned_item("item_owned_alele_runes_and_items_item_t5_abc_0123abcd", &BuffV1::named("x")), Some(0));
        assert_eq!(cat.owned_item("item_owned_alele_runes_and_items_080_item_t5_abc_0123abcd", &BuffV1::named("y")), Some(0));
    }

    pub(crate) const CATALOG_TEXT: &str = r#"{"version": 1, "sourceModId": "alele_runes_and_items", "items": [
        {"gameKey": "item_t1_0_0_0_0_0_0_0", "name": "十字镐", "tier": 1, "itemKind": "equipment",
         "packageValues": {"stats": {"attack": 25}}},
        {"gameKey": "item_t5_134_1_2_101_0_0_0", "name": "黑色切割者", "tier": 5, "itemKind": "equipment",
         "icon": "i_t5_134_1_2_101_0_0_0",
         "packageValues": {"stats": {"attack": 40, "hp": 400, "skill_cooldown_mult": 20}}},
        {"gameKey": "item_t5_213456_0_0_101_0_0_0", "name": "甲", "tier": 5, "itemKind": "equipment",
         "packageValues": {"stats": {"hp": 300}}},
        {"gameKey": "item_t5_213456_0_0_104_0_0_5", "name": "乙", "tier": 5, "itemKind": "equipment",
         "packageValues": {"stats": {"hp": 500, "defence": 40}}},
        {"gameKey": "item_t5_3_0_0_103_0_0_0", "name": "疾射火炮", "tier": 5, "itemKind": "equipment",
         "packageValues": {"stats": {"attack_speed_mult": 35, "crit_chance": 25, "range": 15}}},
        {"gameKey": "runes0_0_0_2", "name": "致命节奏", "tier": 5, "itemKind": "rune", "packageValues": {"stats": {}}}
    ]}"#;

    fn owned(name: &str, f: impl FnOnce(&mut BuffV1)) -> (String, BuffV1) {
        let mut b = BuffV1::named(name);
        f(&mut b);
        (name.to_string(), b)
    }

    #[test]
    fn an_item_without_a_number_that_can_move_is_no_candidate() {
        let cat = Catalog::parse(r#"{"version": 1, "sourceModId": "alele_runes_and_items", "items": [
            {"gameKey": "a", "name": "无数值", "tier": 5, "itemKind": "equipment", "packageValues": {"stats": {}}},
            {"gameKey": "b", "name": "只能加", "tier": 5, "itemKind": "equipment", "packageValues": {"stats": {"toughness": 25}}},
            {"gameKey": "c", "name": "能改", "tier": 5, "itemKind": "equipment", "packageValues": {"stats": {"attack": 40, "toughness": 25}}}
        ]}"#)
        .unwrap();
        let ok: Vec<bool> = ["a", "b", "c"].iter().map(|k| cat.item(k).is_some_and(|(_, item)| changeable(item))).collect();
        assert_eq!(ok, [false, false, true]);
    }

    #[test]
    fn the_catalog_reads_names_tiers_kinds_and_numbers() {
        let cat = Catalog::parse(CATALOG_TEXT).expect("a catalog");
        assert_eq!(cat.mod_id, ITEMS_MOD);
        assert_eq!(cat.items.len(), 6);
        let (i, bc) = cat.item("item_t5_134_1_2_101_0_0_0").unwrap();
        assert_eq!((i, bc.name.as_str(), bc.tier, bc.finished()), (1, "黑色切割者", 5, true));
        assert_eq!(bc.stats.len(), 3);
        assert_eq!(bc.icon, "i_t5_134_1_2_101_0_0_0");
        assert_eq!(icon_text(&bc.icon), "<i#asset/base/aseprite_resources/ingame/item_icons_18x18:i_t5_134_1_2_101_0_0_0>");
        assert_eq!(cat.item("item_t1_0_0_0_0_0_0_0").unwrap().1.icon, "", "no icon named");
        assert_eq!(icon_text(""), "");
        assert_eq!(icon_text("a>b"), "", "nothing a text tag cannot hold");
        assert!(!cat.item("item_t1_0_0_0_0_0_0_0").unwrap().1.finished(), "a part");
        assert!(!cat.item("runes0_0_0_2").unwrap().1.finished(), "a rune");
        assert!(Catalog::parse("{}").is_none() && Catalog::parse("not json").is_none());
    }

    #[test]
    fn an_item_buff_is_told_by_its_cut_key_and_else_by_its_numbers() {
        let cat = Catalog::parse(CATALOG_TEXT).unwrap();
        let (n, b) = owned("item_owned_alele_runes_and_items_item_t5_134_1_2_101__8c2bbef1", |b| b.attack = 40);
        assert_eq!(cat.owned_item(&n, &b), Some(1));
        // two items under one cut key: the numbers tell them apart
        let (n, b) = owned("item_owned_alele_runes_and_items_item_t5_213456_0_0_1_0a1b2c3d", |b| {
            b.hp = 500;
            b.defence = 40;
        });
        assert_eq!(cat.owned_item(&n, &b), Some(3));
        let (n2, b2) = owned("item_owned_alele_runes_and_items_item_t5_213456_0_0_1_ffffffff", |b| b.hp = 300);
        assert_eq!(cat.owned_item(&n2, &b2), Some(2));
        let (n3, b3) = owned("item_owned_alele_runes_and_items_item_t5_213456_0_0_1_eeeeeeee", |b| b.hp = 1);
        assert_eq!(cat.owned_item(&n3, &b3), None, "numbers that match neither: not guessed");
        // not this pack's, not an item buff
        let (n4, b4) = owned("item_owned_riot_items_tfm2_item_t5_134_1_2_101__8c2bbef1", |_| {});
        assert_eq!(cat.owned_item(&n4, &b4), None);
        let (n5, b5) = owned("item_owned_alele_runes_and_items_item_t5_134_1_2_101__nothex!", |_| {});
        assert_eq!(cat.owned_item(&n5, &b5), None);
    }

    #[test]
    fn a_correction_is_a_share_of_each_number_and_never_takes_an_unsigned_one() {
        let mut item = BuffV1::named("item_owned_x");
        item.attack = 40;
        item.hp = 400;
        item.crit_chance = 25;
        item.range = 15;
        item.toughness = 10;
        let nerf = correction(&item, -10, "patch_meta_ai_item_1");
        assert_eq!(nerf.name(), "patch_meta_ai_item_1");
        assert_eq!((nerf.attack, nerf.hp, nerf.crit_chance), (-4, -40, -3), "-2.5 rounds away from zero");
        assert_eq!((nerf.range, nerf.toughness), (0, 0), "a buff cannot take range or tenacity away");
        let buff = correction(&item, 20, "patch_meta_ai_item_1");
        assert_eq!((buff.attack, buff.hp, buff.crit_chance, buff.range, buff.toughness), (8, 80, 5, 3, 2));
        assert!(same_numbers(&nerf, &correction(&item, -10, "other name")));
        assert!(!same_numbers(&nerf, &buff));
        assert!(no_numbers(&correction(&BuffV1::named("x"), -10, "y")));
    }

    #[test]
    fn the_corrections_are_the_changed_items_on_the_holder_once_each() {
        let cat = Catalog::parse(CATALOG_TEXT).unwrap();
        let power: BTreeMap<String, i32> =
            [("item_t5_134_1_2_101_0_0_0".to_string(), -10), ("item_t5_3_0_0_103_0_0_0".to_string(), 0)].into_iter().collect();
        let held = vec![
            owned("item_owned_alele_runes_and_items_item_t5_134_1_2_101__8c2bbef1", |b| {
                b.attack = 40;
                b.hp = 400;
            }),
            owned("item_owned_alele_runes_and_items_item_t5_134_1_2_101__8c2bbef1", |b| b.attack = 40),
            owned("item_owned_alele_runes_and_items_item_t5_3_0_0_103_0_0__12345678", |b| b.attack_speed_mult = 35),
            owned("some_other_buff", |b| b.attack = 99),
        ];
        let out = corrections(&cat, &held, &power);
        assert_eq!(out.len(), 1, "the changed item once; the unchanged one and other buffs none");
        assert_eq!((out[0].name(), out[0].attack, out[0].hp), ("patch_meta_ai_item_1", -4, -40));
    }

    #[test]
    fn only_items_a_match_can_tell_apart_can_change() {
        let cat = Catalog::parse(CATALOG_TEXT).unwrap();
        assert!(cat.identifiable("item_t5_134_1_2_101_0_0_0"), "its cut key names it alone");
        assert!(cat.identifiable("item_t5_213456_0_0_101_0_0_0") && cat.identifiable("item_t5_213456_0_0_104_0_0_5"), "told by numbers");
        assert!(!cat.identifiable("no_such_item"));
        let twins = r#"{"sourceModId": "alele_runes_and_items", "items": [
            {"gameKey": "item4_0_0_0_classic_everfrost", "name": "永霜", "tier": 5, "itemKind": "equipment",
             "packageValues": {"stats": {"hp": 250, "magic_power": 70}}},
            {"gameKey": "item4_0_0_0_classic_everfrost_b", "name": "永霜（另一件）", "tier": 5, "itemKind": "equipment",
             "packageValues": {"stats": {"magic_power": 70.0, "hp": 250}}},
            {"gameKey": "item4_0_0_0_classic_crown", "name": "破碎王后之冕", "tier": 5, "itemKind": "equipment",
             "packageValues": {"stats": {"hp": 250, "magic_power": 60}}}]}"#;
        let cat = Catalog::parse(twins).unwrap();
        assert!(!cat.identifiable("item4_0_0_0_classic_everfrost"), "same cut key, same numbers");
        assert!(cat.identifiable("item4_0_0_0_classic_crown"));
    }

    #[test]
    fn the_builds_keep_each_heros_specified_finished_equipment() {
        let cat = Catalog::parse(CATALOG_TEXT).unwrap();
        let text = r#"{"schema_version": 3, "smart_candidates": [1, 2, 3], "heroes": {
            "league_jinx": {"rune_front": [], "slots": [
                {"slot": 5, "mode": "specified", "item": {"source_mod_id": "alele_runes_and_items", "item_key": "item_t5_3_0_0_103_0_0_0"}},
                {"slot": 6, "mode": "specified", "item": {"item_key": "item_t5_134_1_2_101_0_0_0"}},
                {"slot": 7, "mode": "specified", "item": {"item_key": "item_t5_3_0_0_103_0_0_0"}},
                {"slot": 8, "mode": "specified", "item": {"item_key": "item_t1_0_0_0_0_0_0_0"}},
                {"slot": 9, "mode": "auto"},
                {"slot": 10, "mode": "specified", "item": {"item_key": "not_in_the_catalog"}}]},
            "fighter": {"slots": [{"slot": 5, "mode": "auto"}]}}}"#;
        let b = parse_builds(text.as_bytes(), &cat).expect("builds");
        assert_eq!(b.get("league_jinx").unwrap(), &vec!["item_t5_3_0_0_103_0_0_0".to_string(), "item_t5_134_1_2_101_0_0_0".to_string()]);
        assert!(!b.contains_key("fighter"), "no specified items");
        assert!(parse_builds(b"[]", &cat).is_none());
    }

    #[test]
    fn the_notes_give_each_number_that_moves() {
        let cat = Catalog::parse(CATALOG_TEXT).unwrap();
        let (_, bc) = cat.item("item_t5_134_1_2_101_0_0_0").unwrap();
        let l = lines(bc, 0, -10, true);
        assert!(l.contains(&("攻击力".to_string(), "40".to_string(), "36".to_string())), "{l:?}");
        assert!(l.contains(&("生命值".to_string(), "400".to_string(), "360".to_string())));
        assert!(l.contains(&("技能急速".to_string(), "20".to_string(), "18".to_string())));
        // range (unsigned) never goes down; attack speed and crit do
        let (_, rf) = cat.item("item_t5_3_0_0_103_0_0_0").unwrap();
        let l = lines(rf, -10, -20, false);
        assert!(l.iter().all(|(label, ..)| label != "Range"), "{l:?}");
        assert!(l.contains(&("Attack speed".to_string(), "31".to_string(), "28".to_string())), "{l:?}");
    }

    /// The installed pack read for real (2.9.0; skipped unless asked):
    /// `PATCH_META_AI_ITEMS_DIR=<game>/mods cargo test -- --ignored the_installed_pack_reads --nocapture`.
    #[test]
    #[ignore]
    fn the_installed_pack_reads() {
        let Some(dir) = std::env::var_os(ITEMS_DIR_ENV).map(PathBuf::from) else { return };
        let cat = Catalog::parse(&std::fs::read_to_string(dir.join(ITEMS_MOD).join("item-catalog.json")).unwrap()).unwrap();
        let started = std::time::Instant::now();
        let builds = parse_builds(&std::fs::read(dir.join(BUILDS_MOD).join("ai-tail-builds.json")).unwrap(), &cat).unwrap();
        let used: HashSet<&String> = builds.values().flatten().collect();
        println!(
            "{} items ({} finished with numbers); builds of {} heroes read in {} ms, {} different finished items",
            cat.items.len(),
            cat.items.iter().filter(|i| i.finished() && !i.stats.is_empty()).count(),
            builds.len(),
            started.elapsed().as_millis(),
            used.len()
        );
        // every item buff name the pack's DLL holds: which item it is (numbers unknown here: a shared cut key stays
        // unknown until a match shows the buff)
        let dll = std::fs::read(dir.join(ITEMS_MOD).join(format!("{ITEMS_MOD}.dll"))).unwrap();
        let text = String::from_utf8_lossy(&dll);
        let prefix = format!("{OWNED}{ITEMS_MOD}_");
        let mut names: Vec<String> = Vec::new();
        let mut at = 0;
        while let Some(i) = text[at..].find(&prefix) {
            let start = at + i;
            let end = text[start..].find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).map_or(text.len(), |e| start + e);
            names.push(text[start..end].to_string());
            at = end;
        }
        names.sort();
        names.dedup();
        let known = names.iter().filter(|n| cat.owned_item(n, &BuffV1::named(n)).is_some()).count();
        let finished_used = names
            .iter()
            .filter_map(|n| cat.owned_item(n, &BuffV1::named(n)))
            .filter(|i| used.contains(&cat.items[*i].key))
            .count();
        println!("{} item buff names in the DLL: {known} told apart by the name alone, {finished_used} of them items the builds use", names.len());
        // the notes' icons (2.11.0): every finished item the builds use names a frame of the pack's icon sheet
        let sheet = std::fs::read_to_string(dir.join(ITEMS_MOD).join("aseprite_resources/ingame/item_icons_640X640#data.sprite_sheet")).unwrap();
        let frames: serde_json::Value = serde_json::from_str(sheet.trim_start_matches('\u{feff}')).unwrap();
        let frames = frames["images"].as_object().unwrap();
        let missing: Vec<&String> = used.iter().filter(|k| !frames.contains_key(&cat.item(k).unwrap().1.icon)).copied().collect();
        println!("icons: {} of {} built items have a frame in the pack's sheet", used.len() - missing.len(), used.len());
        assert!(missing.is_empty(), "built items without an icon frame: {missing:?}");
        // the items the builds use, as a match will see them: a buff named by the key cut to 20 characters (the pack
        // makes most names as it goes, not from the DLL's list), with the item's own numbers
        let (mut by_name, mut by_numbers, mut lost) = (0, 0, Vec::new());
        for key in &used {
            let (i, item) = cat.item(key).unwrap();
            let stem: String = key.chars().take(20).collect();
            let name = format!("{OWNED}{ITEMS_MOD}_{stem}_0123abcd");
            let mut buff = BuffV1::named(&name);
            for (k, v) in &item.stats {
                set(&mut buff, *k, v.round() as i64);
            }
            let fresh = Catalog::parse(&std::fs::read_to_string(dir.join(ITEMS_MOD).join("item-catalog.json")).unwrap()).unwrap();
            match fresh.owned_item(&name, &buff) {
                Some(j) if j == i && cat.items.iter().filter(|x| x.key.starts_with(&stem)).count() == 1 => by_name += 1,
                Some(j) if j == i => by_numbers += 1,
                _ => lost.push(item.name.clone()),
            }
        }
        println!("the builds' {} items: {by_name} by the cut key, {by_numbers} by their numbers, not told apart: {lost:?}", used.len());
        assert!(builds.len() > 100 && (by_name + by_numbers) * 100 >= used.len() * 95);
    }
}
