//! GHST Trainer's pages, laid out as VIper's trainer lays out its menu (viper-community/viper,

//! `mods/examples/trainer/src/lib.rs`): Spawn vehicle, Player, Vehicle, Weapons, World, in VIper's order and with

//! VIper's rows, then the pages GHST keeps from leonida-trainer (wanted level, time, teleports) and Settings. The

//! backend behind them: the menu's own size and settings, [`GameActions`] for what is done in the title.

//!

//! A row the game actions cannot do in this run stays on its page, dimmed, with the reason as its help (and in

//! `ghst-trainer.log`).

//!

//! Modified 2026-11-30 for GHST Trainer (from leonida-trainer): VIper's layout and rows; the vehicle and weapon

//! lists from [`crate::catalog`]. Original: ProjectLeonida/mandy 17d47959, d3d12/crates/leonida-menu/src/tree.rs

//! (GPL-3.0-or-later).



use std::sync::OnceLock;



use crate::actions::GameActions;

use crate::catalog::{VEHICLES, WEAPONS};

use crate::classes::{Class, Group, class_of, group_of};

use crate::kit::{

    BRAKE_LABELS, BUCKME_PRESETS, ENGINE_LABELS, NEON_LABELS, PAINT_1_LABELS, PAINT_2_LABELS,

    PAINT_3_LABELS, RIM_PREFIX, SUSPENSION_LABELS, TINT_LABELS, TRANSMISSION_LABELS, WHEEL_LABELS,

};

use crate::knobs;

use crate::model::{Backend, Id, Item, Kind, Page, Value};

use crate::peds::{self, PEDS, PINNED};



const PLAYER: usize = 0;

const CHARACTER: usize = 1;

const WEAPONS_PAGE: usize = 2;

const VEHICLES_PAGE: usize = 3;

const MOTORBIKES_PAGE: usize = 4;

const BOATS_PAGE: usize = 5;

const AIRCRAFT_PAGE: usize = 6;

const TELEPORT: usize = 7;

const WORLD: usize = 8;

const SETTINGS: usize = 9;

const WEATHER: usize = 10;

const TIME: usize = 11;

const CUSTOMIZE: usize = 12;

const INFO: usize = 13;

const ATTRIBUTES: usize = 14;

const MONEY: usize = 15;

const VEHICLE_MORE: usize = 16;

const RIMS_PAGE: usize = 17;

const PAGES: usize = RIMS_PAGE + 1;

const TABS: usize = SETTINGS + 1;



pub const SIDE_LABELS: [&str; 2] = ["右侧", "左侧"];

pub const MOTION_LABELS: [&str; 3] = ["完整", "减弱", "关闭"];

pub const RELATIONSHIP_LABELS: [&str; 5] = [

    "剧情默认",

    "1/4 - 勉强维持",

    "2/4 - 不算火热",

    "3/4 - 爱得发狂",

    "4/4 - 如胶似漆",

];

pub const CRIMINAL_LABELS: [&str; 5] = [

    "剧情默认",

    "1/4 - 疯子",

    "2/4 - 暴力分子",

    "3/4 - 亡命徒",

    "4/4 - 职业罪犯",

];

pub const GIVE_TO: [&str; 2] = ["身上", "地上"];

/// Vehicles tab > Spawn mode (v0.5.3): index 0 in front of you, 1 inside (driver's seat, engine on).

pub const SPAWN_MODES: [&str; 2] = ["前方", "车内"];

/// World > Traffic level and Pedestrian level (v0.5.5): index 1, Medium, is the game's own density.

pub const LEVEL_LABELS: [&str; 3] = ["低", "中", "高"];

pub const GRAVITY_LABELS: [&str; 4] = ["正常", "低", "极低", "无"];

pub const LIGHT_LABELS: [&str; 3] = ["正常", "常亮", "关闭"];

/// Money amounts for Player > Money (ONLINE/RISKY).

/// Player > Money: the preset buttons (acedeeno, v0.5.0): (row id, label, amount). Each adds its amount at once.

pub const MONEY_PRESETS: [(&str, &str, i64); 8] = [

    ("money.add.10000", "+$10,000", 10_000),

    ("money.add.20000", "+$20,000", 20_000),

    ("money.add.30000", "+$30,000", 30_000),

    ("money.add.40000", "+$40,000", 40_000),

    ("money.add.100000", "+$100,000", 100_000),

    ("money.add.200000", "+$200,000", 200_000),

    ("money.add.500000", "+$500,000", 500_000),

    ("money.add.1000000", "+$1,000,000", 1_000_000),

];



pub const NEON_ZONE_HELP: &str = "开启会装上第一套底盘灯并显示；关闭会请求隐藏底盘灯（SUPPRESS_NEONS_ON_VEHICLE）。本作底盘灯为整套联动，前后左右会一起切换，未充分测试。";

/// gta6master's attribute names (`src/app.cpp:528`), in its order.

pub const ATTRIBUTE_LABELS: [&str; 4] = ["生命", "体力", "近战", "专注"];

/// ViceMenu's cheat weapon sets (`menu/menu.cpp:110-112`): row id, label, the collection's name.

pub const WEAPON_SETS: [(&str, &str, &str); 4] = [

    (

        "more.weapons_basic",

        "武器组：基础",

        "LOADOUT_CHEAT_BASIC_WEAPONS",

    ),

    (

        "more.weapons_gunslinger",

        "武器组：神枪手",

        "LOADOUT_CHEAT_GUNSLINGER_WEAPONS",

    ),

    (

        "more.weapons_heavy",

        "武器组：重火力",

        "LOADOUT_CHEAT_HEAVY_WEAPONS",

    ),

    (

        "more.weapons_stealth",

        "武器组：潜行",

        "LOADOUT_CHEAT_STEALTH_WEAPONS",

    ),

];



/// The weather types VIper's World > Weather page offers: the names this game's code and weather data use, with the

/// joaat hash of each (VIper's `viper-layout` `WEATHER_NAMES`).

pub const WEATHERS: [(&str, u32); 19] = [

    ("晴朗", 0x614A_1F91),

    ("清朗", 0x36A8_3D84),

    ("薄雾", 0x5974_E8E5),

    ("大雾", 0xD61B_DE01),

    ("多云", 0x30FD_AF5C),

    ("阴天", 0xBB89_8D2D),

    ("浓阴", 0x19D4_F1D9),

    ("毛毛雨", 0x995C_7F44),

    ("阵雨", 0xE726_79D5),

    ("雨天", 0x54A6_9840),

    ("雷雨", 0xB677_829F),

    ("强雷暴", 0x7C1C_4A13),

    ("飓风", 0x320D_0951),

    ("冰雹", 0x75A9_E268),

    ("沙尘暴", 0xB17F_6111),

    ("极晴", 0x97AA_0A79),

    ("雾霾", 0xAE73_7644),

    ("烟雾", 0x10DC_F4B5),

    ("大风", 0x7877_710D),

];

const WEATHER_LABELS: [&str; 19] = {

    let mut out = [""; 19];

    let mut i = 0;

    while i < 19 {

        out[i] = WEATHERS[i].0;

        i += 1;

    }

    out

};



/// The prefix of a vehicle row's id; the rest is the model's name.

pub const MODEL_PREFIX: &str = "model.";

/// The prefix of a weapon row's id; the rest is its item hash in hex.

pub const WEAPON_PREFIX: &str = "weapon.";



/// VIper's times of day on the World page: label, hour.

pub const TIMES: [(&str, &str, i32); 4] = [

    ("world.morning", "早晨", 8),

    ("world.noon", "正午", 12),

    ("world.evening", "傍晚", 19),

    ("world.night", "夜晚", 0),

];



static EXTRA_MODELS: OnceLock<Vec<String>> = OnceLock::new();



/// Models from `ghst-trainer-vehicles.txt`, listed first on the Spawn vehicle page (once, before the menu is made;

/// later calls change nothing). Names are trimmed and lower-cased.

pub fn set_vehicle_models(names: &[String]) {

    let _ = EXTRA_MODELS.set(names.to_vec());

}



/// The item hash of a weapon row's id.

pub fn weapon_hash(id: &str) -> Option<u32> {

    u32::from_str_radix(id.strip_prefix(WEAPON_PREFIX)?, 16).ok()

}



/// The items' texts live as long as the process: leaked once, when the pages are made.

pub(crate) fn leak(text: String) -> &'static str {

    Box::leak(text.into_boxed_str())

}



/// The Spawn vehicle rows: the user's list (its own names), then every model the title has, by the name it shows.

fn vehicle_items<'a>(extra: impl Iterator<Item = &'a str>) -> Vec<Item> {

    let mut seen: Vec<String> = Vec::new();

    let mut items = Vec::new();

    let mut add = |model: &str, label: Option<&'static str>| {

        let model = model.trim().to_ascii_lowercase();

        if model.is_empty() || seen.contains(&model) {

            return;

        }

        let id = leak(format!("{MODEL_PREFIX}{model}"));

        let label = label.unwrap_or(&id[MODEL_PREFIX.len()..]);

        let help = leak(match class_of(&model) {

            Class::Boat => format!(

                "在附近开阔水域（40米内）刷出 {label} ({model})，不可在陆地刷出。左右键翻页。"

            ),

            Class::Aircraft { floats: true } => format!(

                "在前方刷出 {label} ({model})；该机型可漂浮，也可在水面刷出。左右键翻页。"

            ),

            Class::Aircraft { floats: false } => format!(

                "在前方刷出 {label} ({model})；仅限陆地。左右键翻页。"

            ),

            Class::Land => format!(

                "在前方刷出 {label} ({model})。左右键翻页。"

            ),

        });

        let mut item = Item::new(id, label, help, Kind::Action);

        if MOVED_IN_V0_4_8.contains(&model.as_str()) {

            item = item.new_test();

        }

        if RELABELED_IN_V0_5_2.contains(&model.as_str()) {

            item = item.new_ok().new_test();

        }

        items.push(item);

        seen.push(model);

    };

    for model in extra {

        add(model, None);

    }

    for (shown, model) in VEHICLES {

        add(model, Some(shown));

    }

    items

}



const MOVED_IN_V0_4_8: [&str; 14] = [

    "216cstreamer",

    "blade500",

    "clarion",

    "crake",

    "cretacean",

    "dzy200",

    "dzy80",

    "flatdeck",

    "fortune",

    "hemming",

    "nepa",

    "rhode",

    "tao",

    "torlan",

];



const RELABELED_IN_V0_5_2: [&str; 13] = [

    "alvinov1",

    "ambulance2",

    "cypher",

    "dorado",

    "dubsta",

    "guardiantx2",

    "intruder",

    "nepa",

    "phantom3",

    "shuttle",

    "slamvan",

    "willard",

    "yosemite1500",

];



struct Split {

    vehicles: Vec<Item>,

    motorbikes: Vec<Item>,

    boats: Vec<Item>,

    aircraft: Vec<Item>,

}



fn by_class(items: Vec<Item>) -> Split {

    let (mut boats, mut aircraft, mut yours) = (Vec::new(), Vec::new(), Vec::new());

    let mut groups: Vec<(Group, Vec<Item>)> = Group::ALL.iter().map(|&g| (g, Vec::new())).collect();

    for item in items {

        let model = &item.id[MODEL_PREFIX.len()..];

        match (class_of(model), group_of(model)) {

            (Class::Boat, _) => boats.push(item),

            (Class::Aircraft { .. }, _) => aircraft.push(item),

            (Class::Land, Some(g)) => groups

                .iter_mut()

                .find(|(h, _)| *h == g)

                .expect("every group is listed")

                .1

                .push(item),

            (Class::Land, None) => yours.push(item),

        }

    }

    let (mut vehicles, mut motorbikes) = (Vec::new(), Vec::new());

    if !yours.is_empty() {

        vehicles.push(Item::header("hdr.cars.yours", "我的列表").hide_when_searching());

        vehicles.extend(yours);

    }

    for (g, rows) in groups {

        if rows.is_empty() {

            continue;

        }

        if g.motorbike() {

            motorbikes.push(Item::header(g.id(), g.label()).hide_when_searching());

            motorbikes.extend(rows.into_iter().map(|i| i.new_ok().new_test()));

        } else {

            vehicles.push(Item::header(g.id(), g.label()).hide_when_searching());

            vehicles.extend(rows);

        }

    }

    Split {

        vehicles,

        motorbikes,

        boats,

        aircraft,

    }

}



fn character_items() -> Vec<Item> {

    let mut items = vec![

        action(

            "swap.lead",

            "切换 杰森 / 露西娅",

            "切换至另一位主角。仅限步行，且非切换或黑屏期间。",

        )

        .new_ok()

        .new_test(),

        action(

            "swap.nearest",

            "切换为最近路人",

            "接管10米内最近的存活路人（非剧情角色）。仅限步行。选择“恢复本人”返回。",

        )

        .new_ok()

        .new_test(),

        action(

            "ped.yourself",

            "恢复本人",

            "切回第一次切换前的原始角色，并移除刷出的临时模型。",

        )

        .new_ok()

        .new_test(),

    ];

    let mut seen =

        std::collections::HashSet::from([peds::JASON, peds::LUCIA, peds::MANDY, peds::VICKI]);

    for (name, hash) in PINNED {

        let id = leak(format!("ped.{hash:016x}"));

        let help = leak(format!(

            "切换为 {name}：在身旁生成并接管该角色。仅限步行，选择“恢复本人”返回。"

        ));

        items.push(Item::new(id, name, help, Kind::Action).new_ok().new_test());

    }

    for ped in PEDS.iter().copied() {

        if !seen.insert(ped.hash) {

            continue;

        }

        let id = leak(format!("ped.{:016x}", ped.hash));

        let help = leak(format!(

            "{} ({})：在身旁生成并接管该模型。仅限步行，输入文字可筛选。",

            ped.name, ped.model

        ));

        items.push(

            Item::new(id, ped.name, help, Kind::Action)

                .new_ok()

                .new_test(),

        );

    }

    items

}



pub fn ped_hash(id: &str) -> Option<u64> {

    id.strip_prefix("ped.")

        .filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))

        .and_then(|h| u64::from_str_radix(h, 16).ok())

}



fn weapon_items() -> Vec<Item> {

    let mut items = vec![

        toggle("more.explosive", "爆炸子弹", "射击目标时会发生爆炸。")

            .pinned()

            .new_ok()

            .new_test(),

        toggle("more.one_shot", "一击必杀", "射击敌人可立即击倒。")

            .pinned()

            .new_ok()

            .new_test(),

        action(

            "weapons.full_mod",

            "一键满改当前武器",

            "为当前手持武器装满随机有效配件与涂装（暂未实装，仅记录日志）。",

        )

        .new_test(),

        Item::new(

            "weapons.pickup",

            "给予方式",

            "身上：直接放入背包；地上：掉落在脚边拾取。每次启动重置，不写入 ini。",

            Kind::Choice(&GIVE_TO),

        )

        .pinned(),

        action(

            "weapons.loadout",

            "给予武器配置包",

            "按 ghst-trainer.ini 配置发放武器及弹药。",

        )

        .pinned(),

    ];

    for (id, label, _) in WEAPON_SETS {

        items.push(

            action(

                id,

                label,

                "发放游戏内置的作弊武器组。",

            )

            .pinned()

            .new_test(),

        );

    }

    let mut last = "";

    for w in WEAPONS {

        if w.group != last {

            last = w.group;

            items.push(Item::header(

                leak(format!(

                    "hdr.weapon.{group}",

                    group = w.group.to_ascii_lowercase().replace(' ', "_")

                )),

                w.group,

            ));

        }

        let id = leak(format!("{WEAPON_PREFIX}{:08x}", w.hash));

        let help = leak(format!(

            "{}：获取该武器并附带250发弹药。左右键翻页。",

            w.group

        ));

        items.push(Item::new(id, w.name, help, Kind::Action));

    }

    items

}



fn current_vehicle_items() -> Vec<Item> {

    vec![

        Item::new(

            "vehicles.spawn_mode",

            "刷车模式",

            "前方：刷在身前；车内：直接坐进驾驶座并打火（拖车与火车始终刷在前方）。",

            Kind::Choice(&SPAWN_MODES),

        )

        .hide_when_searching()

        .new_ok()

        .new_test(),

        Item::header("hdr.vehicle.current", "当前载具").hide_when_searching(),

        action(

            "vehicle.flip",

            "翻正载具",

            "将载具重新翻回轮子上。",

        )

        .hide_when_searching()

        .new_test(),

        action("vehicle.boost", "瞬间加速", "向前猛推载具。")

            .hide_when_searching()

            .new_test(),

        toggle(

            "vehicle.god",

            "载具无敌",

            "当前乘坐的载具不会受到任何伤害。",

        )

        .hide_when_searching(),

        toggle(

            "vehicle.engine",

            "引擎开关",

            "启动或熄灭引擎；熄灭后将保持关闭状态。",

        )

        .hide_when_searching(),

        toggle(

            "vehicle.power",

            "增强动力",

            "最高速度与加速力提升50%。",

        )

        .hide_when_searching(),

        page(

            "go.vehicle_more",

            "更多载具选项",

            "氮气、重装冲撞、车门、车灯、轮胎与改装等。",

            VEHICLE_MORE,

        )

        .hide_when_searching()

        .new_test(),

        Item::header("hdr.vehicle.spawn", "刷出载具"),

    ]

}



const fn toggle(id: Id, label: &'static str, help: &'static str) -> Item {

    Item::new(id, label, help, Kind::Toggle)

}

const fn action(id: Id, label: &'static str, help: &'static str) -> Item {

    Item::new(id, label, help, Kind::Action)

}

const fn page(id: Id, label: &'static str, help: &'static str, to: usize) -> Item {

    Item::new(id, label, help, Kind::Submenu(to))

}



/// The pages; the first nine are the icon tabs.

pub fn pages() -> Vec<Page> {

    let mut pages = vec![

        Page {

            title: "",

            items: Vec::new(),

            searchable: false,

            tab: false

        };

        PAGES

    ];

    let mark_tab = |p: &mut Page, title: &'static str, items: Vec<Item>, searchable: bool| {

        p.title = title;

        p.items = items;

        p.searchable = searchable;

        p.tab = true;

    };

    mark_tab(

        &mut pages[PLAYER],

        "玩家",

        vec![

            toggle("player.god", "无敌模式", "免疫一切伤害。").new_ok().new_test(),

            toggle("player.never_wanted", "永不通缉", "警察永远不会通缉你。").new_test(),

            action(

                "player.heat_clear",

                "清除通缉与热度",

                "甩掉警察并清除警局案件记录与通缉热度。",

            )

            .new_ok()

            .new_test(),

            action("player.heal", "回满生命", "立即恢复生命值与各项状态。").new_test(),

            toggle("player.ammo", "无限弹药", "无需换弹，弹药永不耗尽。").new_test(),

            page("go.money", "金钱（线上/高风险）", "预设金额立即到账；超过 $20,000 会先解除钱包上限。", MONEY).new_test(),

            toggle("player.stamina", "无限体力", "奔跑和游泳不消耗体力。"),

            toggle("player.fast_run", "疾跑", "冲刺速度提升50%。").new_test(),

            toggle("player.proof_bullet", "防弹", "免疫子弹伤害。"),

            toggle("player.proof_fire", "防火", "免疫火焰伤害。"),

            toggle("player.proof_explosion", "防爆", "免疫爆炸伤害。"),

            toggle("player.proof_fall", "免摔落伤害", "高处坠落不会受伤。"),

            toggle("player.no_ragdoll", "防击倒布娃娃", "受击时不会倒地翻滚。").new_test(),

            page("go.character", "角色", "切换为游戏内任意NPC，支持搜索。", CHARACTER),

            Item::new(

                "player.relationship",

                "关系状态",

                "固定杰森与露西娅的关系等级（1-4），或保持剧情默认。",

                Kind::Choice(&RELATIONSHIP_LABELS),

            ),

            Item::new(

                "player.criminal",

                "犯罪倾向",

                "固定杰森与露西娅的犯罪倾向（1-4），或保持剧情默认。",

                Kind::Choice(&CRIMINAL_LABELS),

            ),

            Item::new(

                "player.wanted",

                "通缉等级",

                "设置通缉星数（0-6星），立即生效。",

                Kind::Number { min: 0.0, max: 6.0, step: 1.0, decimals: 0, suffix: "" },

            )

            .new_test(),

            Item::header("hdr.player.more", "更多功能 (v0.4.0)"),

            toggle("more.invisible", "隐身", "无人能看到你。").new_ok(),

            toggle("more.police_ignore", "警察无视", "警察对你视而不见。").new_test(),

            toggle("more.everyone_ignore", "全员无视", "所有人对你毫无反应。").new_ok(),

            toggle("more.super_jump", "超级跳跃", "跳得更高更远。").new_ok(),

            toggle("more.noclip", "穿墙飞行", "W/S 前后，空格/Ctrl 升降，Shift 加速。").new_ok(),

            toggle("more.freeze", "原地冻结", "锁定位置无法移动。").new_ok(),

            toggle("more.breath", "超长屏息", "大幅延长水下屏息时间。").new_ok(),

            action("more.armour", "补满状态与护甲", "生命、体力、护甲全部回满。").new_ok(),

            toggle("player.regen", "生命恢复", "受伤时每半秒自动恢复5%最大生命值。").new_test(),

            page("go.attributes", "属性", "调整露西娅与杰森的各项属性等级。", ATTRIBUTES).new_test(),

        ],

        false,

    );

    pages[CHARACTER] = Page {

        title: "角色",

        items: character_items(),

        searchable: true,

        tab: true,

    };

    pages[WEAPONS_PAGE] = Page {

        title: "武器",

        items: weapon_items(),

        searchable: true,

        tab: true,

    };

    let extra = EXTRA_MODELS

        .get()

        .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>())

        .unwrap_or_default();

    let split = by_class(vehicle_items(extra.into_iter()));

    let mut vehicles = current_vehicle_items();

    vehicles.extend(split.vehicles);

    pages[VEHICLES_PAGE] = Page {

        title: "载具",

        items: vehicles,

        searchable: true,

        tab: true,

    };

    pages[MOTORBIKES_PAGE] = Page {

        title: "摩托",

        items: split.motorbikes,

        searchable: true,

        tab: true,

    };

    pages[BOATS_PAGE] = Page {

        title: "船只",

        items: split.boats,

        searchable: true,

        tab: true,

    };

    pages[AIRCRAFT_PAGE] = Page {

        title: "飞行器",

        items: split.aircraft,

        searchable: true,

        tab: true,

    };

    pages[TELEPORT] = Page {

        title: "传送",

        items: vec![

            action(

                "world.waypoint",

                "传送至标记点",

                "传送到地图标记点（驾驶陆地载具会一并带过去，船只传至水面）。",

            )

            .new_test(),

            action(

                "teleport.vehicle_waypoint",

                "载具传送至标记点",

                "驾驶陆地载具时，将载具连同你一起传至标记点最近的道路上。",

            )

            .new_ok()

            .new_test(),

            action("teleport.save", "保存位置", "记住当前位置（槽位1）。"),

            action("teleport.load", "返回保存位置", "传回槽位1记录的位置。"),

            action("teleport.undo", "撤销传送", "返回上次传送前的位置。").new_test(),

            action("teleport.forward", "前进 10 米", "向前短距离瞬移。"),

            action("more.tp_fwd50", "前进 50 米", "带载具向前长距离瞬移。").new_ok(),

            action("more.tp_up", "上升 10 米", "垂直向上瞬移。").new_ok(),

            action("more.tp_down", "下降 10 米", "垂直向下瞬移。").new_ok(),

            action("more.tp_other", "传送至另一主角", "前往杰森或露西娅身旁。").new_ok(),

            action("more.bring_other", "召唤另一主角", "将另一位主角传送至你身旁。").new_ok(),

            action("more.tp_save2", "保存位置 2", "记住当前位置到槽位2。").new_ok(),

            action("more.tp_load2", "前往位置 2", "传回槽位2记录的位置。").new_ok(),

            action("more.tp_save3", "保存位置 3", "记住当前位置到槽位3。").new_ok(),

            action("more.tp_load3", "前往位置 3", "传回槽位3记录的位置。").new_ok(),

        ],

        searchable: false,

        tab: true,

    };

    let mut world = Vec::new();

    world.push(action("world.clear_area", "清空周围", "清除周围的车流与行人。"));

    world.extend([

        toggle("more.traffic_on", "车流", "开启/关闭随机交通车流。").new_test(),

        Item::new("more.traffic_level", "车流密度", "调整车流密度：低(0.3x)、中(1x)、高(2x)。", Kind::Choice(&LEVEL_LABELS)).new_test(),

        toggle("more.peds_on", "行人", "开启/关闭随机行人。").new_test(),

        Item::new("more.peds_level", "行人密度", "调整行人密度：低(0.3x)、中(1x)、高(2x)。", Kind::Choice(&LEVEL_LABELS)).new_test(),

    ]);

    for (id, label, hour) in TIMES {

        world.push(action(id, label, leak(format!("将时间设为 {hour}:00。"))));

    }

    world.extend([

        toggle("time.paused", "锁定时间", "暂停时间流逝。"),

        page("go.weather", "天气", "切换游戏天气。", WEATHER),

        toggle("world.slow", "慢动作", "全局0.3倍速。").new_test(),

        action("world.skip_mission", "跳过任务", "直接完成并跳过当前剧情任务（需开启任务脚本补丁）。").new_test(),

        toggle("world.skip_checkpoint", "失败跳过检查点", "任务失败界面始终显示跳过检查点。").new_test(),

        action("world.skip_cutscene", "跳过过场", "跳过当前过场动画。").new_test(),

        toggle("world.mission_patches", "允许任务脚本补丁", "跳过任务/检查点所需开关，默认关闭。").new_test(),

        page("go.time", "时间设置", "调整具体小时或同步系统时间。", TIME),

        action("world.inspect", "检测信息", "将当前位置与世界信息写入 ghst-trainer.log。"),

        action("world.companion", "刷出同伴", "在前方生成一个面向你的NPC。"),

        action("world.prop", "刷出道具", "在前方地面生成一个道具。"),

        action("world.look", "查看准星目标", "检测正前方的实体信息。"),

        action("more.sunrise", "日出", "将时间设为 6:00。").new_ok(),

        toggle("more.no_cops", "无随机警车", "禁止巡逻警车生成。").new_ok(),

        toggle("more.no_trains", "无随机列车", "禁止列车生成。").new_ok(),

        toggle("more.no_boats", "无随机船只", "禁止随机船只生成。").new_ok(),

        toggle("more.peds_flee", "行人逃跑", "让周围所有行人四散奔逃。").new_ok(),

        Item::new("more.gravity", "重力", "降低全局重力。", Kind::Choice(&GRAVITY_LABELS)).new_test(),

        Item::new("more.rain", "降雨", "设置降雨强度。", Kind::Number { min: 0.0, max: 1.0, step: 0.25, decimals: 2, suffix: "" }).new_ok(),

        Item::new("more.wind", "风速", "设置风速大小。", Kind::Number { min: 0.0, max: 12.0, step: 1.0, decimals: 0, suffix: " m/s" }).new_ok(),

        action("more.clear_effects", "清除滤镜", "移除当前屏幕特效滤镜。").new_ok(),

        action("more.stop_shake", "停止镜头震动", "稳定当前镜头。").new_ok(),

        action("more.next_radio", "下一首电台", "切换电台下一首歌曲。").new_ok(),

        page("go.info", "信息", "查看坐标、速度、生命、通缉与FPS。", INFO).new_ok(),

    ]);

    pages[WORLD] = Page {

        title: "世界",

        items: world,

        searchable: false,

        tab: true,

    };

    pages[WEATHER] = Page {

        title: "天气",

        items: vec![

            Item::new("weather.type", "天气类型", "选择固定天气，直到切回自然循环。", Kind::Choice(&WEATHER_LABELS)),

            action("weather.natural", "自然循环", "恢复游戏自然天气变化。"),

            toggle("weather.freeze", "锁定天气", "禁止天气发生变化。"),

        ],

        searchable: false,

        tab: false,

    };

    pages[TIME] = Page {

        title: "时间设置",

        items: vec![

            Item::new("time.hour", "小时", "设置当前时间（0-23点）。", Kind::Number { min: 0.0, max: 23.0, step: 1.0, decimals: 0, suffix: ":00" }),

            action("time.forward", "快进 1 小时", "时间向后推1小时。"),

            action("time.back", "后退 1 小时", "时间向前退1小时。"),

            toggle("time.system", "同步系统时间", "与电脑当前时间保持一致。"),

        ],

        searchable: false,

        tab: false,

    };

    pages[SETTINGS] = Page {

        title: "设置",

        items: vec![

            Item::new("menu.scale", "菜单缩放", "调整菜单整体大小。", Kind::Number { min: 0.6, max: 1.6, step: 0.05, decimals: 2, suffix: "x" }),

            Item::new("menu.side", "菜单位置", "选择菜单靠屏幕右侧或左侧。", Kind::Choice(&SIDE_LABELS)),

            Item::new("menu.opacity", "面板透明度", "调整背景玻璃面板的不透明度。", Kind::Number { min: 80.0, max: 100.0, step: 5.0, decimals: 0, suffix: "%" }),

            Item::new("menu.motion", "动画效果", "完整播放全部动画；减弱仅保留选中框；关闭无动画。", Kind::Choice(&MOTION_LABELS)),

            toggle("settings.mission_patches", "允许任务脚本补丁", "默认关闭。跳过任务与检查点需要修改脚本字节。"),

            toggle("settings.previews", "图片预览框", "高亮载具或武器时在菜单下方显示图片预览。").new_ok().new_test(),

            toggle("settings.ghost", "幽灵预览", "浏览刷车列表时在前方显示半透明载具虚影。").new_ok().new_test(),

            action("settings.badges", "星标说明", "绿=新且已验证，橙=新或改动待测，红=损坏，灰=待定。").new_test(),

            action("settings.about", "关于", "查看菜单说明与快捷键。"),

        ],

        searchable: false,

        tab: true,

    };

    pages[VEHICLE_MORE] = Page {

        title: "更多载具选项",

        items: vec![

            action("more.veh_fix_tyres", "修复轮胎", "修补所有爆掉的轮胎。").new_test(),

            toggle("more.veh_tyres", "防弹轮胎", "轮胎永不爆裂。").new_ok(),

            toggle("more.veh_autorepair", "自动修复", "车辆受损时自动修复并保持防爆轮胎与无敌。").new_ok().new_test(),

            toggle("more.veh_invisible", "载具隐身", "无人能看到你的载具。").new_ok(),

            toggle("more.veh_seatbelt", "安全带", "骑摩托不摔飞，撞车不飞出挡风玻璃。").new_ok(),

            action("more.veh_doors_open", "打开所有车门", "打开载具全部车门。").new_ok(),

            action("more.veh_doors_shut", "关闭所有车门", "关闭载具全部车门。").new_ok(),

            action("more.veh_lock", "锁车", "锁定车门。").new_ok(),

            action("more.veh_unlock", "解锁", "解锁车门。").new_ok(),

            toggle("more.veh_spawn_clean", "纯净刷车", "刷出的车标记为非被盗、归你所有、无追踪器。").new_ok().new_test(),

            action("more.veh_remove_tracker", "移除追踪器", "移除当前载具的追踪器并标记归你所有。").new_ok().new_test(),

            action("more.veh_register", "注册载具", "将当前载具登记到你名下并尝试关联车库记录。").new_ok().new_test(),

            Item::new("more.veh_lights", "车灯模式", "正常、常亮或关闭。", Kind::Choice(&LIGHT_LABELS)).new_test(),

            action("more.veh_windows_down", "降下车窗", "摇下所有车窗。").new_test(),

            action("more.veh_windows_up", "升起车窗", "摇上所有车窗。").new_test(),

            action("more.veh_jump", "载具跳跃", "使载具向上跳起。").new_ok(),

            action("more.veh_stop", "瞬间急停", "让载具立刻刹停。").new_ok(),

            Item::new("more.veh_power", "动力倍率", "调整载具动力倍率（1x为原厂）。", Kind::Number { min: 1.0, max: 50.0, step: 1.0, decimals: 0, suffix: "x" }).new_test(),

            Item::new("more.veh_speed_limit", "最高限速", "限制载具最高速度，0为不限速。", Kind::Number { min: 0.0, max: 100.0, step: 5.0, decimals: 0, suffix: " m/s" }).new_test(),

            Item::new("more.veh_dirt", "污垢程度", "0为干净，15为极脏。", Kind::Number { min: 0.0, max: 15.0, step: 1.0, decimals: 0, suffix: "" }).new_ok(),

            action("more.veh_enter_nearest", "进入最近载具", "直接坐进50米内最近载具的驾驶座。").new_ok(),

            action("more.veh_explode", "引爆载具", "引爆当前载具（请先下车）。").new_ok(),

            toggle("more.nos", "NOS 氮气", "开启后在车内按住 Left Shift 加速。").new_test(),

            Item::new("more.nos_strength", "NOS 强度", "调整氮气推力大小。", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),

            toggle("more.juggernaut", "重装冲撞", "驾驶时无敌并撞飞周围8米内的车辆。").new_test(),

            Item::new("more.juggernaut_strength", "冲撞力度", "调整重装冲撞击飞其他车辆的力度。", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),

            page("go.customize", "载具改装", "性能、喷漆、车窗膜、底盘灯与轮毂。", CUSTOMIZE).new_test(),

            Item::header("hdr.vehicle.mycars", "我的车库"),

            action("garage.list", "列出我的车辆", "只读：将名下车辆清单写入日志。").new_ok().new_test(),

            action("garage.spawn_all", "围绕我刷出全部车辆", "在周围环绕刷出你拥有的车辆（最多40辆）。").new_ok().new_test(),

            action("garage.clear", "清除已刷出的车库车", "仅清除上面功能刷出的车辆，不影响存档车库。").new_ok().new_test(),

            Item::header("hdr.vehicle.fuel", "燃油与仪表"),

            action("fuel.refuel", "加满油", "将当前载具油箱加满。").new_ok().new_test(),

            toggle("fuel.infinite", "无限燃油", "当前载具油量永不减少。").new_ok().new_test(),

            toggle("vehicle.speedo", "车速表", "关菜单开车时在右下角显示速度面板（mph）。").new_ok().new_test(),

            Item::header("hdr.vehicle.unlocks", "解锁内容"),

            action("unlock.all", "解锁全部配件与武器", "解锁改车店与武器店中的竞赛/剧情锁定物品（请先备份存档）。").new_ok().new_test(),

            toggle("unlock.keep", "保持解锁", "每10秒检查并重新解锁。").new_ok().new_test(),

        ],

        searchable: false,

        tab: false,

    };

    pages[CUSTOMIZE] = Page {

        title: "载具改装",

        items: vec![

            toggle("more.nitrous", "氮气系统", "为当前载具加装并保持氮气满额。").new_test(),

            Item::header("hdr.custom.performance", "性能改装"),

            action("custom.max_all", "一键满配性能", "安装最高级引擎与变速箱配件。").new_ok().new_test(),

            Item::new("custom.engine", "引擎", "切换引擎配件。", Kind::Choice(&ENGINE_LABELS)).new_ok().new_test(),

            Item::new("custom.transmission", "变速箱", "切换变速箱配件。", Kind::Choice(&TRANSMISSION_LABELS)).new_ok().new_test(),

            Item::new("custom.brakes", "刹车", "切换刹车配件。", Kind::Choice(&BRAKE_LABELS)).new_ok().new_test(),

            Item::new("custom.suspension", "悬挂", "切换悬挂配件。", Kind::Choice(&SUSPENSION_LABELS)).new_ok().new_test(),

            Item::header("hdr.custom.cosmetics", "外观改装"),

            Item::new("custom.primary", "主色", "更改主色调喷漆。", Kind::Choice(&PAINT_1_LABELS)).new_ok().new_test(),

            Item::new("custom.secondary", "副色", "更改副色调喷漆。", Kind::Choice(&PAINT_2_LABELS)).new_ok().new_test(),

            Item::new("custom.paint3", "第三色", "更改第三色（装饰/拉花）。", Kind::Choice(&PAINT_3_LABELS)).new_ok().new_test(),

            Item::new("custom.tint", "车窗贴膜", "更改车窗贴膜深浅。", Kind::Choice(&TINT_LABELS)).new_ok().new_test(),

            Item::new("custom.neon_colour", "底盘灯颜色", "安装指定颜色的底盘灯套件。", Kind::Choice(&NEON_LABELS)).new_ok().new_test(),

            Item::new("custom.wheels", "车轮样式", "切换车轮样式编号。", Kind::Choice(&WHEEL_LABELS)).new_ok().new_test(),

            page("go.rims", "轮毂列表", "按名称浏览并搜索475款轮毂。", RIMS_PAGE).new_ok().new_test(),

            action("custom.random", "随机改装", "随机主副色、贴膜、车轮与轮毂。").new_ok().new_test(),

            action("custom.stock", "恢复原厂", "移除GHST本次为当前载具加装的配件。").new_test(),

            toggle("custom.neon_front", "前底盘灯", NEON_ZONE_HELP).new_test(),

            toggle("custom.neon_sides", "侧底盘灯", NEON_ZONE_HELP).new_test(),

            toggle("custom.neon_rear", "后底盘灯", NEON_ZONE_HELP).new_test(),

            action("custom.light_colour", "大灯颜色", "切换大灯色温配件。").new_test(),

            action("custom.livery", "涂装拉花", "切换车辆涂装。").new_test(),

            action("custom.body", "车身套件", "切换车身/宽体/空力套件。").new_test(),

            action("custom.plates", "车牌样式", "切换车牌样式。").new_test(),

            action("custom.horn", "喇叭", "切换喇叭配件。").new_test(),

            action("custom.siren", "警笛", "切换警笛/警灯配件。").new_test(),

            action("custom.tires", "轮胎", "切换轮胎外观。").new_test(),

            action("custom.spoiler", "尾翼", "切换尾翼配件。").new_test(),

            action("custom.bumpers", "保险杠", "切换前后保险杠。").new_test(),

            action("custom.hood", "引擎盖", "切换引擎盖。").new_test(),

            action("custom.skirts", "侧裙", "切换侧裙。").new_test(),

            action("custom.exhaust", "排气管", "切换排气管。").new_test(),

            action("custom.roof", "车顶", "切换车顶配件。").new_test(),

            action("custom.interior", "内饰", "切换内饰配件。").new_test(),

            action("custom.seats", "座椅", "切换座椅配件。").new_test(),

            action("custom.tail_tint", "尾灯熏黑", "切换尾灯贴膜。").new_test(),

            action("custom.pearlescent", "珠光漆", "切换珠光漆效果。").new_test(),

        ],

        searchable: false,

        tab: false,

    };

    pages[RIMS_PAGE] = Page {

        title: "轮毂",

        items: crate::parts_data::RIMS

            .iter()

            .map(|&(name, part)| {

                Item::new(

                    leak(format!("{RIM_PREFIX}{part:08X}")),

                    name,

                    "为当前载具安装此轮毂，支持输入筛选。",

                    Kind::Action,

                )

                .new_ok()

                .new_test()

            })

            .collect(),

        searchable: true,

        tab: false,

    };

    pages[INFO] = Page {

        title: "信息",

        items: vec![

            action("info.position", "当前坐标", "在底部与日志中显示当前位置。").new_ok(),

            action("info.speed", "当前速度", "显示你或载具的移动速度。").new_ok(),

            action("info.health", "生命值", "显示当前生命值与上限。").new_ok(),

            action("info.wanted", "通缉等级", "显示当前通缉星数与上限。").new_ok(),

            action("info.fps", "帧率 (FPS)", "显示当前游戏每秒更新次数。").new_ok(),

        ],

        searchable: false,

        tab: false,

    };

    let mut attributes = Vec::new();

    for (c, who) in ["露西娅", "杰森"].iter().enumerate() {

        attributes.push(Item::header(leak(format!("hdr.attr.{c}")), who));

        for (a, name) in ATTRIBUTE_LABELS.iter().enumerate() {

            attributes.push(

                Item::new(

                    leak(format!("attr.{c}.{a}")),

                    name,

                    leak(format!("{who}的{name}等级（0-100），立即生效。")),

                    Kind::Number {

                        min: 0.0,

                        max: 100.0,

                        step: 5.0,

                        decimals: 0,

                        suffix: "",

                    },

                )

                .new_test(),

            );

        }

    }

    pages[ATTRIBUTES] = Page {

        title: "属性",

        items: attributes,

        searchable: false,

        tab: false,

    };

    pages[MONEY] = Page {

        title: "金钱",

        items: MONEY_PRESETS

            .iter()

            .map(|&(id, label, _)| {

                action(

                    id,

                    label,

                    "高风险：立即为故事模式增加对应现金（请先备份存档）。",

                )

                .new_ok()

                .new_test()

            })

            .chain(std::iter::once(

                action(

                    "money.status",

                    "钱包与银行余额",

                    "只读查看当前现金、藏匿金、银行余额与总额。",

                )

                .new_ok()

                .new_test(),

            ))

            .chain(std::iter::once(Item::header("hdr.money.buckme", "BuckMe 银行")))

            .chain(BUCKME_PRESETS.iter().map(|&(id, label, _)| {

                action(

                    id,

                    label,

                    "请先备份存档。向 BuckMe 银行账户存入对应金额（仅限故事模式）。",

                )

                .new_ok()

                .new_test()

            }))

            .collect(),

        searchable: false,

        tab: false,

    };

    let _ = TABS;

    crate::sixm::mark(&mut pages);

    pages

}



pub struct Leonida {

    pub game: Box<dyn GameActions>,

}



impl Leonida {

    pub fn new(game: Box<dyn GameActions>) -> Leonida {

        Leonida { game }

    }

}



fn menus_own(id: Id) -> bool {

    id.starts_with("go.")

        || matches!(

            id,

            "menu.scale"

                | "menu.side"

                | "menu.opacity"

                | "menu.motion"

                | "settings.mission_patches"

                | "world.mission_patches"

                | "settings.previews"

                | "settings.ghost"

                | "vehicles.spawn_mode"

                | "settings.about"

                | "settings.badges"

        )

}



impl Backend for Leonida {

    fn value(&self, id: Id) -> Value {

        match id {

            "menu.scale" => Value::Number(f64::from(knobs::MENU_SCALE.get())),

            "menu.side" => {

                Value::Index(knobs::MENU_SIDE.load(std::sync::atomic::Ordering::Relaxed) as usize)

            }

            "menu.opacity" => Value::Number((f64::from(knobs::MENU_OPACITY.get()) * 100.0).round()),

            "menu.motion" => {

                Value::Index(knobs::MENU_MOTION.load(std::sync::atomic::Ordering::Relaxed) as usize)

            }

            "settings.mission_patches" | "world.mission_patches" => {

                Value::Bool(crate::config::mission_patches())

            }

            "weapons.pickup" => Value::Index(usize::from(crate::config::weapon_pickups())),

            "settings.previews" => {

                Value::Bool(knobs::PREVIEWS.load(std::sync::atomic::Ordering::Relaxed))

            }

            "settings.ghost" => Value::Bool(crate::config::ghost_preview()),

            "vehicles.spawn_mode" => Value::Index(usize::from(crate::config::spawn_inside())),

            id if menus_own(id) => Value::None,

            id => self.game.value(id),

        }

    }



    fn set(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {

        let result = self.set_row(id, value);

        crate::sixm::note_apply(id, &result);

        result

    }



    fn available(&self, id: Id) -> Result<(), String> {

        if menus_own(id) {

            Ok(())

        } else {

            self.game.available(id)

        }

    }

}



impl Leonida {

    fn set_row(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {

        match (id, value) {

            ("settings.previews", Value::Bool(on)) => {

                knobs::PREVIEWS.store(on, std::sync::atomic::Ordering::Relaxed);

                return Ok(Some(format!("图片预览已{}。", if on { "开启" } else { "关闭" })));

            }

            ("settings.ghost", Value::Bool(on)) => {

                crate::config::set_ghost_preview(on);

                knobs::log(&format!(

                    "ghost: Ghost preview {}",

                    if on { "on" } else { "off" }

                ));

                return Ok(Some(format!(

                    "幽灵预览已{}。",

                    if on { "开启" } else { "关闭" }

                )));

            }

            ("vehicles.spawn_mode", value) => {

                let inside = match value {

                    Value::Index(i) => i != 0,

                    Value::Bool(on) => on,

                    _ => !crate::config::spawn_inside(),

                };

                crate::config::set_spawn_inside(inside);

                knobs::log(&format!("spawnmode: {}", SPAWN_MODES[usize::from(inside)]));

                return Ok(Some(if inside {

                    "刷车模式：车内。将直接坐进驾驶座并打火。".to_owned()

                } else {

                    "刷车模式：前方。载具将刷在你的前方。".to_owned()

                }));

            }

            ("menu.scale", Value::Number(v)) => knobs::MENU_SCALE.set(v as f32),

            ("menu.side", Value::Index(i)) => {

                knobs::MENU_SIDE.store(u8::from(i != 0), std::sync::atomic::Ordering::Relaxed);

            }

            ("menu.opacity", Value::Number(v)) => {

                let v = (v / 100.0).clamp(0.80, 1.0) as f32;

                knobs::MENU_OPACITY.set(v);

            }

            ("menu.motion", Value::Index(i)) => {

                knobs::MENU_MOTION.store(i.min(2) as u8, std::sync::atomic::Ordering::Relaxed);

            }

            ("settings.mission_patches" | "world.mission_patches", Value::Bool(on)) => {

                crate::config::set_mission_patches(on);

                return Ok(Some(if on {

                    "任务脚本补丁已开启：跳过任务与失败跳过检查点现已可用。".to_owned()

                } else {

                    "任务脚本补丁已关闭：跳过任务与失败跳过检查点已禁用。".to_owned()

                }));

            }

            ("settings.badges", _) => {

                return Ok(Some("星标说明：绿=新且已验证，橙=新或改动（需在游戏内测试），红=损坏，灰=待定。".into()));

            }

            ("settings.about", _) => {

                return Ok(Some(format!(

                    "GHST Trainer {}：F4 打开/关闭菜单；方向键或小键盘移动，Enter 或 5 确认，Backspace 或 0 返回。仅限单人模式使用。",

                    env!("CARGO_PKG_VERSION")

                )));

            }

            ("weapons.pickup", value) => {

                let on = match value {

                    crate::model::Value::Index(i) => i != 0,

                    crate::model::Value::Bool(on) => on,

                    _ => false,

                };

                return self

                    .game

                    .apply("weapons.pickup", crate::model::Value::Bool(on));

            }

            (id, value) if !menus_own(id) => return self.game.apply(id, value),

            _ => {}

        }

        Ok(None)

    }

}