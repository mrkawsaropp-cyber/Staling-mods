//! Starling Economy Shop 3.3.0 for Sunrise (Starling 0.9.x), by Mr.Kawsar.
//! Ported from the Horizon build: same catalogue, prices, missions, VIP and ranks. Only the glue changed:
//! menus are a registered `MenuPart`, commands are `Command::executes`, and the shop saves its files in
//! `<world>/.sunrise-mod-data/starling_economy_shop/` with plain `std::fs`.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use mod_api::{
    Command, CommandSource, Flow, Hooks, Host, Identifier, ItemStack, MenuClickedEvent, MenuPart,
    MenuRemovedEvent, MenuReplace, PlayerLoggedInEvent, RegisterCommandsEvent, Registrar,
    RegistrationContext, ServerHost, Text,
};

const MOD_ID: &str = "starling_economy_shop";
const MENU_TITLE: &str = "Economy Shop";

const fn coins(n: u64) -> u64 {
    n * 100
}

/// Every priced item: (id, buy price, sell price) in cents. A sell price of 0 means the shop does not buy it.
/// Sell prices start from EZShop 1.0 (diamond, iron ingot, dirt, gold ingot, coal, stone) and BasicShop's
/// categories. Buy prices are set so that nothing can be bought, smelted or crafted, and sold for a profit.
/// Edit or delete lines here: the Sell page, Sell All, /sellall, Top Sellers and the price list all follow this table.
const CATALOG: &[(&str, u64, u64)] = &[
    // Miner
    ("minecraft:cobblestone", coins(10), coins(1)),
    ("minecraft:stone", coins(12), coins(5)),
    ("minecraft:dirt", coins(3), coins(1)),
    ("minecraft:grass_block", coins(3), 0),
    ("minecraft:coal", coins(12), coins(5)),
    ("minecraft:coal_block", coins(108), coins(45)),
    ("minecraft:raw_copper", coins(10), coins(4)),
    ("minecraft:raw_copper_block", coins(90), coins(36)),
    ("minecraft:copper_ore", coins(16), 0),
    ("minecraft:copper_ingot", coins(20), coins(8)),
    ("minecraft:raw_iron", coins(20), coins(8)),
    ("minecraft:raw_iron_block", coins(180), coins(72)),
    ("minecraft:iron_ore", coins(20), 0),
    ("minecraft:deepslate_iron_ore", coins(20), 0),
    ("minecraft:iron_ingot", coins(25), coins(10)),
    ("minecraft:iron_block", coins(225), coins(90)),
    ("minecraft:iron_nugget", coins(3), 0),
    ("minecraft:raw_gold", coins(125), coins(10)),
    ("minecraft:raw_gold_block", coins(1125), coins(90)),
    ("minecraft:nether_gold_ore", coins(125), 0),
    ("minecraft:gold_ingot", coins(125), coins(50)),
    ("minecraft:gold_block", coins(1125), coins(450)),
    ("minecraft:gold_nugget", coins(8), 0),
    ("minecraft:redstone", coins(12), coins(5)),
    ("minecraft:redstone_block", coins(108), coins(45)),
    ("minecraft:redstone_torch", coins(18), coins(7)),
    ("minecraft:repeater", coins(35), coins(14)),
    ("minecraft:comparator", coins(45), coins(18)),
    ("minecraft:piston", coins(60), coins(24)),
    ("minecraft:sticky_piston", coins(80), coins(32)),
    ("minecraft:observer", coins(55), coins(22)),
    ("minecraft:dispenser", coins(50), coins(20)),
    ("minecraft:dropper", coins(45), coins(18)),
    ("minecraft:hopper", coins(100), 0),
    ("minecraft:target", coins(40), coins(16)),
    ("minecraft:lever", coins(8), coins(3)),
    ("minecraft:daylight_detector", coins(65), coins(26)),
    ("minecraft:redstone_lamp", coins(35), coins(14)),
    ("minecraft:tripwire_hook", coins(15), coins(6)),
    ("minecraft:stone_button", coins(5), coins(2)),
    ("minecraft:stone_pressure_plate", coins(12), coins(5)),
    ("minecraft:lightning_rod", coins(30), coins(12)),
    // Premium / harder-to-obtain redstone components (added in 2.0.0)
    ("minecraft:sculk_sensor", coins(350), coins(100)),
    ("minecraft:calibrated_sculk_sensor", coins(1200), coins(350)),
    ("minecraft:crafter", coins(900), coins(270)),
    ("minecraft:copper_bulb", coins(180), coins(54)),
    ("minecraft:trapped_chest", coins(120), coins(36)),
    ("minecraft:note_block", coins(90), coins(27)),
    ("minecraft:rail", coins(15), coins(6)),
    ("minecraft:powered_rail", coins(35), coins(14)),
    ("minecraft:detector_rail", coins(25), coins(10)),
    ("minecraft:activator_rail", coins(25), coins(10)),
    ("minecraft:tnt", coins(45), coins(18)),
    ("minecraft:lapis_lazuli", coins(15), coins(6)),
    ("minecraft:lapis_block", coins(135), coins(54)),
    ("minecraft:diamond", coins(250), coins(100)),
    ("minecraft:diamond_block", coins(2250), coins(900)),
    ("minecraft:deepslate_diamond_ore", coins(250), 0),
    ("minecraft:emerald", coins(150), coins(60)),
    ("minecraft:emerald_block", coins(1350), coins(540)),
    ("minecraft:obsidian", coins(50), coins(20)),
    ("minecraft:quartz", coins(30), coins(12)),
    ("minecraft:amethyst_shard", coins(20), coins(8)),
    ("minecraft:ancient_debris", coins(1000), coins(400)),
    ("minecraft:netherite_scrap", coins(1000), 0),
    ("minecraft:netherite_ingot", coins(5000), 0),
    ("minecraft:netherite_block", coins(45000), 0),
    ("minecraft:copper_block", coins(180), coins(72)),
    ("minecraft:prismarine_shard", coins(25), coins(10)),
    ("minecraft:prismarine_crystals", coins(35), coins(14)),
    ("minecraft:amethyst_block", coins(180), coins(72)),
    ("minecraft:crying_obsidian", coins(100), coins(40)),
    ("minecraft:tuff", coins(8), coins(3)),
    ("minecraft:calcite", coins(12), coins(5)),
    ("minecraft:dripstone_block", coins(10), coins(4)),
    ("minecraft:pointed_dripstone", coins(8), coins(3)),
    ("minecraft:deepslate_copper_ore", coins(18), coins(7)),
    ("minecraft:gold_ore", coins(125), coins(50)),
    ("minecraft:deepslate_gold_ore", coins(130), coins(52)),
    ("minecraft:lapis_ore", coins(18), coins(7)),
    ("minecraft:deepslate_lapis_ore", coins(20), coins(8)),
    ("minecraft:redstone_ore", coins(15), coins(6)),
    ("minecraft:deepslate_redstone_ore", coins(18), coins(7)),
    ("minecraft:emerald_ore", coins(150), coins(60)),
    ("minecraft:deepslate_emerald_ore", coins(160), coins(64)),
    ("minecraft:nether_quartz_ore", coins(35), coins(14)),
    ("minecraft:glowstone_dust", coins(18), coins(7)),
    ("minecraft:glowstone", coins(72), coins(28)),
    ("minecraft:soul_sand", coins(12), coins(5)),
    ("minecraft:soul_soil", coins(12), coins(5)),
    ("minecraft:basalt", coins(8), coins(3)),
    ("minecraft:blackstone", coins(8), coins(3)),
    ("minecraft:netherrack", coins(3), coins(1)),
    ("minecraft:end_stone", coins(15), coins(6)),
    ("minecraft:purpur_block", coins(20), coins(8)),
    ("minecraft:shroomlight", coins(40), coins(16)),
    // Farmer
    ("minecraft:wheat_seeds", coins(2), coins(1)),
    ("minecraft:wheat", coins(5), coins(2)),
    ("minecraft:carrot", coins(5), coins(2)),
    ("minecraft:potato", coins(5), coins(2)),
    ("minecraft:beetroot_seeds", coins(2), coins(1)),
    ("minecraft:beetroot", coins(5), coins(2)),
    ("minecraft:sugar_cane", coins(4), coins(1)),
    ("minecraft:bamboo", coins(7), 450),
    ("minecraft:cactus", coins(4), coins(1)),
    ("minecraft:pumpkin", coins(8), coins(3)),
    ("minecraft:melon_slice", coins(2), coins(1)),
    ("minecraft:nether_wart", coins(10), coins(4)),
    ("minecraft:cocoa_beans", coins(6), coins(2)),
    ("minecraft:kelp", coins(2), coins(1)),
    ("minecraft:sweet_berries", coins(3), coins(1)),
    ("minecraft:melon_seeds", coins(3), coins(1)),
    ("minecraft:pumpkin_seeds", coins(3), coins(1)),
    ("minecraft:glow_berries", coins(5), coins(2)),
    ("minecraft:hay_block", coins(45), coins(18)),
    ("minecraft:bee_nest", coins(100), coins(40)),
    ("minecraft:honeycomb", coins(15), coins(6)),
    ("minecraft:sea_pickle", coins(8), coins(3)),
    ("minecraft:mangrove_propagule", coins(8), coins(3)),
    ("minecraft:torchflower_seeds", coins(25), coins(10)),
    ("minecraft:pitcher_pod", coins(25), coins(10)),
    ("minecraft:pink_petals", coins(6), coins(2)),
    ("minecraft:hanging_roots", coins(5), coins(2)),
    ("minecraft:big_dripleaf", coins(18), coins(7)),
    ("minecraft:small_dripleaf", coins(8), coins(3)),
    ("minecraft:spore_blossom", coins(35), coins(14)),
    ("minecraft:lily_pad", coins(8), coins(3)),
    ("minecraft:vine", coins(5), coins(2)),
    ("minecraft:brown_mushroom", coins(5), coins(2)),
    ("minecraft:red_mushroom", coins(5), coins(2)),
    ("minecraft:warped_fungus", coins(8), coins(3)),
    ("minecraft:crimson_fungus", coins(8), coins(3)),
    // Hunter
    ("minecraft:rotten_flesh", coins(2), coins(1)),
    ("minecraft:bone", coins(4), coins(2)),
    ("minecraft:bone_block", coins(36), coins(18)),
    ("minecraft:string", coins(4), coins(2)),
    ("minecraft:spider_eye", coins(6), coins(3)),
    ("minecraft:gunpowder", coins(8), coins(4)),
    ("minecraft:ender_pearl", coins(50), coins(20)),
    ("minecraft:slime_ball", coins(15), coins(6)),
    ("minecraft:slime_block", coins(135), coins(54)),
    ("minecraft:blaze_rod", coins(30), coins(12)),
    ("minecraft:ghast_tear", coins(100), coins(40)),
    ("minecraft:magma_cream", coins(25), coins(10)),
    ("minecraft:leather", coins(8), coins(3)),
    ("minecraft:feather", coins(4), coins(2)),
    ("minecraft:shulker_shell", coins(150), coins(60)),
    ("minecraft:phantom_membrane", coins(40), coins(16)),
    ("minecraft:rabbit_foot", coins(35), coins(14)),
    ("minecraft:blaze_powder", coins(20), coins(8)),
    ("minecraft:nautilus_shell", coins(250), coins(100)),
    ("minecraft:wither_skeleton_skull", coins(1200), coins(450)),
    ("minecraft:skeleton_skull", coins(250), coins(90)),
    ("minecraft:creeper_head", coins(300), coins(110)),
    ("minecraft:piglin_head", coins(350), coins(130)),
    ("minecraft:dragon_head", coins(2500), coins(900)),
    ("minecraft:rabbit_hide", coins(8), coins(3)),
    ("minecraft:armadillo_scute", coins(35), coins(14)),
    ("minecraft:breeze_rod", coins(90), coins(35)),
    ("minecraft:ominous_trial_key", coins(500), coins(180)),
    ("minecraft:trial_key", coins(150), coins(55)),
    ("minecraft:ominous_bottle", coins(120), coins(45)),
    // Woodcutter
    ("minecraft:oak_log", coins(10), coins(4)),
    ("minecraft:birch_log", coins(10), coins(4)),
    ("minecraft:spruce_log", coins(10), coins(4)),
    ("minecraft:jungle_log", coins(10), coins(4)),
    ("minecraft:acacia_log", coins(10), coins(4)),
    ("minecraft:dark_oak_log", coins(10), coins(4)),
    ("minecraft:mangrove_log", coins(10), coins(4)),
    ("minecraft:cherry_log", coins(10), coins(4)),
    ("minecraft:oak_sapling", coins(5), coins(2)),
    ("minecraft:birch_sapling", coins(5), coins(2)),
    ("minecraft:spruce_sapling", coins(5), coins(2)),
    ("minecraft:jungle_sapling", coins(5), coins(2)),
    ("minecraft:acacia_sapling", coins(5), coins(2)),
    ("minecraft:dark_oak_sapling", coins(5), coins(2)),
    ("minecraft:oak_leaves", coins(3), coins(1)),
    ("minecraft:spruce_leaves", coins(3), coins(1)),
    ("minecraft:azalea", coins(8), coins(3)),
    ("minecraft:flowering_azalea", coins(12), coins(5)),
    ("minecraft:stick", coins(2), coins(1)),
    ("minecraft:cherry_sapling", coins(7), coins(3)),
    ("minecraft:azalea_leaves", coins(5), coins(2)),
    ("minecraft:flowering_azalea_leaves", coins(7), coins(3)),
    ("minecraft:mangrove_roots", coins(6), coins(2)),
    ("minecraft:muddy_mangrove_roots", coins(8), coins(3)),
    ("minecraft:bamboo_block", coins(45), coins(18)),
    ("minecraft:stripped_oak_log", coins(12), coins(5)),
    ("minecraft:stripped_spruce_log", coins(12), coins(5)),
    ("minecraft:stripped_birch_log", coins(12), coins(5)),
    ("minecraft:stripped_jungle_log", coins(12), coins(5)),
    ("minecraft:stripped_acacia_log", coins(12), coins(5)),
    ("minecraft:stripped_dark_oak_log", coins(12), coins(5)),
    ("minecraft:stripped_mangrove_log", coins(12), coins(5)),
    ("minecraft:stripped_cherry_log", coins(12), coins(5)),
    // Fisher
    ("minecraft:cod", coins(15), coins(6)),
    ("minecraft:salmon", coins(20), coins(8)),
    ("minecraft:pufferfish", coins(50), coins(20)),
    ("minecraft:tropical_fish", coins(60), coins(25)),
    ("minecraft:ink_sac", coins(10), coins(4)),
    ("minecraft:glow_ink_sac", coins(25), coins(10)),
    ("minecraft:turtle_scute", coins(100), coins(40)),
    ("minecraft:potion", coins(60), coins(20)),
    ("minecraft:angler_pottery_sherd", coins(150), coins(55)),
    ("minecraft:snort_pottery_sherd", coins(150), coins(55)),
    ("minecraft:shelter_pottery_sherd", coins(150), coins(55)),
    ("minecraft:blade_pottery_sherd", coins(150), coins(55)),
    ("minecraft:heart_pottery_sherd", coins(150), coins(55)),
    ("minecraft:heartoftherose_pottery_sherd", coins(150), coins(55)),
    ("minecraft:flow_pottery_sherd", coins(150), coins(55)),
    ("minecraft:guster_pottery_sherd", coins(150), coins(55)),
    // Adventurer
    ("minecraft:heart_of_the_sea", coins(2500), coins(1000)),
    ("minecraft:saddle", coins(300), coins(120)),
    ("minecraft:name_tag", coins(150), coins(60)),
    ("minecraft:iron_horse_armor", coins(200), coins(80)),
    ("minecraft:golden_horse_armor", coins(250), coins(100)),
    ("minecraft:diamond_horse_armor", coins(500), coins(200)),
    ("minecraft:sponge", coins(800), coins(320)),
    ("minecraft:echo_shard", coins(800), coins(300)),
    ("minecraft:music_disc_13", coins(1000), coins(400)),
    ("minecraft:music_disc_cat", coins(1000), coins(400)),
    ("minecraft:elytra", coins(5000), 0),
    ("minecraft:totem_of_undying", coins(2500), coins(1000)),
    ("minecraft:dragon_breath", coins(500), coins(200)),
    ("minecraft:music_disc_blocks", coins(1100), coins(420)),
    ("minecraft:music_disc_chirp", coins(1100), coins(420)),
    ("minecraft:music_disc_far", coins(1100), coins(420)),
    ("minecraft:music_disc_mall", coins(1100), coins(420)),
    ("minecraft:music_disc_mellohi", coins(1100), coins(420)),
    ("minecraft:music_disc_stal", coins(1100), coins(420)),
    ("minecraft:music_disc_strad", coins(1100), coins(420)),
    ("minecraft:music_disc_ward", coins(1100), coins(420)),
    ("minecraft:music_disc_11", coins(1100), coins(420)),
    ("minecraft:music_disc_wait", coins(1100), coins(420)),
    ("minecraft:music_disc_otherside", coins(1500), coins(550)),
    ("minecraft:music_disc_5", coins(1800), coins(650)),
    ("minecraft:music_disc_pigstep", coins(2200), coins(800)),
    ("minecraft:music_disc_relic", coins(1800), coins(650)),
    ("minecraft:music_disc_creator", coins(1800), coins(650)),
    ("minecraft:music_disc_creator_music_box", coins(1800), coins(650)),
    ("minecraft:music_disc_precipice", coins(1800), coins(650)),
    ("minecraft:goat_horn", coins(250), coins(90)),
    ("minecraft:recovery_compass", coins(500), coins(180)),
    ("minecraft:sniffer_egg", coins(600), coins(220)),
    // Food catalogue: all vanilla edible items listed in the Food category.
    ("minecraft:apple", coins(8), coins(3)),
    ("minecraft:baked_potato", coins(10), coins(4)),
    ("minecraft:beetroot_soup", coins(16), coins(6)),
    ("minecraft:rabbit_stew", coins(28), coins(11)),
    ("minecraft:dried_kelp", coins(4), coins(1)),
    ("minecraft:enchanted_golden_apple", coins(5000), 0),
    ("minecraft:bread", coins(10), coins(4)),
    ("minecraft:poisonous_potato", coins(8), coins(2)),
    ("minecraft:mushroom_stew", coins(18), coins(7)),
    ("minecraft:suspicious_stew", coins(35), coins(12)),
    ("minecraft:beef", coins(12), coins(5)),
    ("minecraft:cooked_beef", coins(20), coins(8)),
    ("minecraft:porkchop", coins(12), coins(5)),
    ("minecraft:cooked_porkchop", coins(20), coins(8)),
    ("minecraft:chicken", coins(10), coins(4)),
    ("minecraft:cooked_chicken", coins(16), coins(6)),
    ("minecraft:mutton", coins(10), coins(4)),
    ("minecraft:cooked_mutton", coins(18), coins(7)),
    ("minecraft:rabbit", coins(12), coins(5)),
    ("minecraft:cooked_rabbit", coins(20), coins(8)),
    ("minecraft:cooked_cod", coins(18), coins(7)),
    ("minecraft:cooked_salmon", coins(22), coins(9)),
    ("minecraft:chorus_fruit", coins(15), coins(6)),
    ("minecraft:cookie", coins(5), coins(2)),
    ("minecraft:cake", coins(45), coins(18)),
    ("minecraft:pumpkin_pie", coins(18), coins(7)),
    ("minecraft:honey_bottle", coins(25), coins(10)),
    ("minecraft:melon", coins(18), coins(7)),
    // Big-ticket items that are bought but never sold back
    ("minecraft:golden_apple", coins(200), 0),
    ("minecraft:golden_carrot", coins(50), 0),
    ("minecraft:trident", coins(5000), 0),
    ("minecraft:mace", coins(8000), 0),
    ("minecraft:ender_chest", coins(1500), 0),
    ("minecraft:shulker_box", coins(1800), 0),
    ("minecraft:anvil", coins(300), 0),
    ("minecraft:experience_bottle", coins(300), 0),
    ("minecraft:ender_eye", coins(120), 0),
    // Enchanting supplies (added in 3.2.0)
    ("minecraft:book", coins(12), coins(3)),
    ("minecraft:bookshelf", coins(45), coins(12)),
    ("minecraft:enchanting_table", coins(180), coins(45)),
    ("minecraft:grindstone", coins(35), coins(8)),
    // Naturally spawning hostile mob spawn eggs (separate prices; spawners require block-entity data support).
    ("minecraft:zombie_spawn_egg", coins(180), 0),
    ("minecraft:skeleton_spawn_egg", coins(200), 0),
    ("minecraft:creeper_spawn_egg", coins(250), 0),
    ("minecraft:spider_spawn_egg", coins(160), 0),
    ("minecraft:cave_spider_spawn_egg", coins(220), 0),
    ("minecraft:witch_spawn_egg", coins(300), 0),
    ("minecraft:slime_spawn_egg", coins(180), 0),
    ("minecraft:enderman_spawn_egg", coins(400), 0),
    ("minecraft:drowned_spawn_egg", coins(190), 0),
    ("minecraft:husk_spawn_egg", coins(180), 0),
    ("minecraft:stray_spawn_egg", coins(210), 0),
    ("minecraft:phantom_spawn_egg", coins(280), 0),
    ("minecraft:silverfish_spawn_egg", coins(160), 0),
    ("minecraft:endermite_spawn_egg", coins(220), 0),
    ("minecraft:blaze_spawn_egg", coins(500), 0),
    ("minecraft:wither_skeleton_spawn_egg", coins(550), 0),
    ("minecraft:guardian_spawn_egg", coins(450), 0),
    ("minecraft:evoker_spawn_egg", coins(650), 0),
    ("minecraft:vindicator_spawn_egg", coins(350), 0),
    ("minecraft:pillager_spawn_egg", coins(300), 0),
    ("minecraft:ravager_spawn_egg", coins(900), 0),
    ("minecraft:bogged_spawn_egg", coins(260), 0),
    ("minecraft:breeze_spawn_egg", coins(500), 0),
];

/// Items that can only be bought a limited number of times per player. Counts reset when the server restarts.
const LIMITS: &[(&str, u64)] = &[
    ("minecraft:heart_of_the_sea", 1),
    ("minecraft:music_disc_13", 1),
    ("minecraft:music_disc_cat", 1),
    ("minecraft:echo_shard", 4),
    ("minecraft:ancient_debris", 8),
    ("minecraft:shulker_shell", 8),
    ("minecraft:netherite_scrap", 8),
    ("minecraft:netherite_ingot", 2),
    ("minecraft:ghast_tear", 16),
    ("minecraft:sponge", 16),
];

/// Price of any item that is not in CATALOG and is not a tool or armour piece, in cents.
const DEFAULT_BUY_CENTS: u64 = 99;
/// Number of item slots on one page of a category or the price list.
const PAGE_SIZE: usize = 28;

/// What a player starts with.
const START_BALANCE_CENTS: u64 = coins(1000);

/// Dynamic selling: every unit sold lowers that item's sell price, and the drop fades over time.
/// SATURATION_UNITS is how many units of one item bring its price to half; the drop halves every
/// RECOVERY_HALF_LIFE_SECS of real time. Set DYNAMIC_PRICING to false for fixed prices.
const DYNAMIC_PRICING: bool = true;
const SATURATION_UNITS: f64 = 4096.0;
const RECOVERY_HALF_LIFE_SECS: f64 = 1800.0;

/// Daily reward: DAILY_BASE_CENTS plus DAILY_STREAK_BONUS_CENTS for each extra day in a row (up to DAILY_MAX_STREAK).
const DAILY_COOLDOWN_SECS: u64 = 24 * 3600;
const DAILY_STREAK_WINDOW_SECS: u64 = 48 * 3600;
const DAILY_BASE_CENTS: u64 = coins(50);
const DAILY_STREAK_BONUS_CENTS: u64 = coins(10);
const DAILY_MAX_STREAK: u32 = 10;

/// Daily deals: DEAL_COUNT items from the Farmer to Adventurer part of CATALOG cost DEAL_DISCOUNT_PERCENT less for one UTC day.
const DEAL_COUNT: usize = 3;
const DEAL_DISCOUNT_PERCENT: u64 = 25;

/// Purchases at or above this total need a second click to confirm.
const CONFIRM_ABOVE_CENTS: u64 = coins(1000);
/// Most items one player can keep in Favourites (one page).
const FAVOURITES_LIMIT: usize = 28;

/// Each UTC day one catalogue category sells for this much more.
const FEATURED_BONUS_PERCENT: u64 = 25;
/// Bonus for finishing the daily contract, as a percentage of the base value of the items asked for.
const CONTRACT_BONUS_PERCENT: u64 = 25;
/// Tell players about the daily reward, the featured category and the contract when they join.
const WELCOME_MESSAGE: bool = true;
/// Name shown in the join welcome header. Change this to a server/community name if desired.
const WELCOME_BRAND: &str = "Mr.Kawsar | Starling Economy Shop";

const CATEGORY_NAMES: [&str; 6] = ["Miner", "Farmer", "Hunter", "Woodcutter", "Fisher", "Adventurer"];

/// Daily missions: every UTC day MISSION_SLOTS missions are picked from a pool of nine. Rewards are fixed cash amounts,
/// so they cannot be farmed by trading more. Finishing all of them pays MISSION_BONUS_CENTS on top.
const MISSION_SLOTS: usize = 5;
const VIP_MISSION_SLOTS: usize = 3;
const MISSION_BONUS_CENTS: u64 = coins(50);

/// Files inside the world's mod data folder (<world>/.sunrise-mod-data/starling_economy_shop/).
const WALLET_FILE: &str = "wallets.txt";
const STATS_FILE: &str = "stats.txt";
const HISTORY_FILE: &str = "history.txt";
const DAILY_FILE: &str = "daily.txt";
const FAVOURITES_FILE: &str = "favourites.txt";
const PLAYERSTATS_FILE: &str = "playerstats.txt";
const CONTRACTS_FILE: &str = "contracts.txt";
const MISSIONS_FILE: &str = "missions.txt";
const VIP_MISSIONS_FILE: &str = "vip_missions.txt";
const VIP_FILE: &str = "vip.txt";
const XP_FILE: &str = "shop_xp.txt";
const VIP_PASS_PRICE_CENTS: u64 = coins(5000);
/// VIP members pay 15% less when buying items from the shop.
const VIP_BUY_DISCOUNT_PERCENT: u64 = 15;
/// VIP members receive 25% more money when selling items to the shop.
const VIP_SELL_BONUS_PERCENT: u64 = 25;
const VIP_DAILY_BONUS_PERCENT: u64 = 50;
/// VIP members receive extra cash from mission completions.
const VIP_MISSION_BONUS_PERCENT: u64 = 25;
/// VIP members receive a larger daily contract payout.
const VIP_CONTRACT_BONUS_PERCENT: u64 = 50;
/// Newest transactions kept per player.
const HISTORY_LIMIT: usize = 20;

/// Message templates (EZShop's config.yml messages). %amount% becomes a money amount.
const MSG_SELL_SUCCESS: &str = "[Shop] You have sold your items for %amount%.";
const MSG_INVALID_ITEMS: &str = "[Shop] No sellable items found.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Buy,
    Sell,
    Balance,
    Prices,
    Categories,
    Blocks,
    Ores,
    Food,
    Tools,
    Combat,
    Misc,
    Redstone,
    Enchanting,
    MobEggs,
    Farmer,
    Hunter,
    Woodcutter,
    Fisher,
    Adventurer,
    TopSellers,
    Market,
    History,
    Favourites,
    Deals,
    Stats,
    Missions,
    Quantity,
    ShopRank,
    Vip,
}

struct Session {
    window: i32,
    page: Page,
    page_index: usize,
    sell_slots: HashMap<usize, u32>,
    pending_item: Option<(&'static str, &'static str)>,
    return_page: Option<(Page, usize)>,
}

#[derive(Default)]
pub struct Shared {
    sessions: Mutex<HashMap<u128, Session>>,
    // In-memory wallet for this development milestone. Persistent world saving is a later step.
    balances: Mutex<HashMap<u128, u64>>,
    // Sales statistics for the Top Sellers page: catalogue index -> (units sold, cents paid out).
    stats: Mutex<HashMap<usize, (u64, u64)>>,
    // Purchases of limited items: (player, item id) -> units bought since the server started.
    purchased: Mutex<HashMap<(u128, String), u64>>,
    // Recent transactions per player, oldest first.
    history: Mutex<HashMap<u128, Vec<String>>>,
    // True once the saved wallets, stats and history have been read from the world.
    loaded: Mutex<bool>,
    // Recent sales per catalogue item for dynamic prices: index -> (units, unix time of last update).
    recent: Mutex<HashMap<usize, (f64, u64)>>,
    // Daily reward: player -> (unix time of last claim, current streak).
    daily: Mutex<HashMap<u128, (u64, u32)>>,
    // Favourite item ids per player.
    favourites: Mutex<HashMap<u128, Vec<String>>>,
    // A big purchase waiting for its confirming click: player -> (item id, quantity).
    armed: Mutex<HashMap<u128, (String, u64)>>,
    // Lifetime totals per player for the My Stats page.
    pstats: Mutex<HashMap<u128, PlayerStats>>,
    // Daily contract progress: player -> (UTC day number, units sold, reward paid).
    contracts: Mutex<HashMap<u128, (u64, u64, bool)>>,
    // Daily mission progress per player.
    missions: Mutex<HashMap<u128, MissionState>>,
    // Separate daily progress for VIP-only missions.
    vip_missions: Mutex<HashMap<u128, VipMissionState>>,
    // Permanent VIP ownership, saved per world.
    vip: Mutex<HashSet<u128>>,
    // Virtual shop XP: (unclaimed XP, total XP claimed). Claiming is manual; trades never auto-claim it.
    shop_xp: Mutex<HashMap<u128, (u64, u64)>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MissionKind {
    SellUnits,
    EarnCents,
    Variety,
    CategoryUnits(usize),
    ClaimDaily,
    DealBuy,
    SellAll,
    BuyUnits,
    BuySpendCents,
    CommonMonsterDrops,
    NetherMonsterDrops,
    RareMonsterDrops,
}

#[derive(Clone, Copy)]
struct Mission {
    kind: MissionKind,
    target: u64,
    reward: u64,
}

/// One player's mission progress for one UTC day. `done` means finished and paid.
#[derive(Clone, Copy, Default)]
struct MissionState {
    day: u64,
    progress: [u64; MISSION_SLOTS],
    done: [bool; MISSION_SLOTS],
    bonus_paid: bool,
    variety_mask: u128,
}

#[derive(Clone, Copy, Default)]
struct VipMissionState {
    day: u64,
    progress: [u64; VIP_MISSION_SLOTS],
    done: [bool; VIP_MISSION_SLOTS],
    bonus_paid: bool,
}

/// Something a player did that missions can count.
#[derive(Clone, Copy)]
enum Activity {
    Sold { index: usize, units: u64, cents: u64 },
    Bought { deal: bool, units: u64, cents: u64 },
    Claimed,
    UsedSellAll,
}

/// The missions for one UTC day. The same for every player.
fn missions_today(now: u64) -> Vec<Mission> {
    let day = now / 86_400;
    // A different category from the featured one, so one category is not rewarded twice.
    let category = ((day + 3) % 6) as usize;
    let pool = [
        Mission { kind: MissionKind::SellUnits, target: 120, reward: coins(40) },
        Mission { kind: MissionKind::EarnCents, target: coins(400), reward: coins(50) },
        Mission { kind: MissionKind::Variety, target: 6, reward: coins(60) },
        Mission { kind: MissionKind::CategoryUnits(category), target: 48, reward: coins(50) },
        Mission { kind: MissionKind::ClaimDaily, target: 1, reward: coins(20) },
        Mission { kind: MissionKind::DealBuy, target: 1, reward: coins(25) },
        Mission { kind: MissionKind::SellAll, target: 1, reward: coins(15) },
        Mission { kind: MissionKind::BuyUnits, target: 16, reward: coins(35) },
        Mission { kind: MissionKind::BuySpendCents, target: coins(500), reward: coins(40) },
        Mission { kind: MissionKind::CommonMonsterDrops, target: 32, reward: coins(45) },
        Mission { kind: MissionKind::NetherMonsterDrops, target: 12, reward: coins(65) },
        Mission { kind: MissionKind::RareMonsterDrops, target: 4, reward: coins(90) },
    ];
    let hash = day.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(11).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let start = ((hash >> 13) % pool.len() as u64) as usize;
    // These steps are coprime with the 12-entry pool, so the five daily missions never repeat.
    let steps = [1usize, 5, 7, 11];
    let step = steps[((hash >> 29) % steps.len() as u64) as usize];
    (0..MISSION_SLOTS).map(|n| pool[(start + n * step) % pool.len()]).collect()
}

/// Three extra daily objectives available only to permanent VIP members.
fn vip_missions_today(now: u64) -> [Mission; VIP_MISSION_SLOTS] {
    let day = now / 86_400;
    let rotation = (day % 3) as u64;
    [
        Mission { kind: MissionKind::SellUnits, target: 160 + rotation * 20, reward: coins(120) },
        Mission { kind: MissionKind::NetherMonsterDrops, target: 8 + rotation * 2, reward: coins(180) },
        Mission { kind: MissionKind::RareMonsterDrops, target: 3 + rotation, reward: coins(250) },
    ]
}

/// Counts one activity toward the missions. Returns the missions finished by it, whether the all-missions bonus
/// was just earned, and whether any progress changed. It pays nothing: the caller does.
fn apply_activity(state: &mut MissionState, missions: &[Mission], activity: Activity) -> (Vec<usize>, bool, bool) {
    let mut finished: Vec<usize> = Vec::new();
    let mut changed = false;
    for (slot, mission) in missions.iter().enumerate().take(MISSION_SLOTS) {
        if state.done[slot] { continue; }
        let before = state.progress[slot];
        let after = match (mission.kind, activity) {
            (MissionKind::SellUnits, Activity::Sold { units, .. }) => before.saturating_add(units),
            (MissionKind::EarnCents, Activity::Sold { cents, .. }) => before.saturating_add(cents),
            (MissionKind::Variety, Activity::Sold { index, .. }) => {
                if index < 128 {
                    state.variety_mask |= 1u128 << index;
                }
                u64::from(state.variety_mask.count_ones())
            }
            (MissionKind::CategoryUnits(category), Activity::Sold { index, units, .. }) if category_of(index) == category => {
                before.saturating_add(units)
            }
            (MissionKind::ClaimDaily, Activity::Claimed) => 1,
            (MissionKind::DealBuy, Activity::Bought { deal: true, .. }) => before.saturating_add(1),
            (MissionKind::SellAll, Activity::UsedSellAll) => before.saturating_add(1),
            (MissionKind::BuyUnits, Activity::Bought { units, .. }) => before.saturating_add(units),
            (MissionKind::BuySpendCents, Activity::Bought { cents, .. }) => before.saturating_add(cents),
            (MissionKind::CommonMonsterDrops, Activity::Sold { index, units, .. }) if is_common_monster_drop(index) => before.saturating_add(units),
            (MissionKind::NetherMonsterDrops, Activity::Sold { index, units, .. }) if is_nether_monster_drop(index) => before.saturating_add(units),
            (MissionKind::RareMonsterDrops, Activity::Sold { index, units, .. }) if is_rare_monster_drop(index) => before.saturating_add(units),
            _ => before,
        };
        if after != before {
            changed = true;
            state.progress[slot] = after;
        }
        if after >= mission.target {
            state.done[slot] = true;
            finished.push(slot);
        }
    }
    let bonus = !state.bonus_paid && missions.len() >= MISSION_SLOTS && state.done.iter().all(|done| *done);
    if bonus {
        state.bonus_paid = true;
    }
    (finished, bonus, changed)
}

/// Monster-hunt contracts count monster loot turned in through the shop's Sell menu.
/// The current API integration exposes inventory sales, not a verified entity-kill event.
fn sold_item_is(index: usize, ids: &[&str]) -> bool {
    CATALOG.get(index).map(|entry| ids.contains(&entry.0)).unwrap_or(false)
}

fn is_common_monster_drop(index: usize) -> bool {
    sold_item_is(index, &[
        "minecraft:rotten_flesh", "minecraft:bone", "minecraft:string",
        "minecraft:spider_eye", "minecraft:gunpowder", "minecraft:slime_ball",
    ])
}

fn is_nether_monster_drop(index: usize) -> bool {
    sold_item_is(index, &[
        "minecraft:blaze_rod", "minecraft:ghast_tear", "minecraft:magma_cream",
        "minecraft:blaze_powder",
    ])
}

fn is_rare_monster_drop(index: usize) -> bool {
    sold_item_is(index, &[
        "minecraft:ender_pearl", "minecraft:phantom_membrane",
        "minecraft:wither_skeleton_skull", "minecraft:breeze_rod",
    ])
}

fn mission_title(mission: &Mission) -> String {
    match mission.kind {
        MissionKind::SellUnits => format!("Sell {} items", mission.target),
        MissionKind::EarnCents => format!("Earn {} from sales", money(mission.target)),
        MissionKind::Variety => format!("Sell {} different items", mission.target),
        MissionKind::CategoryUnits(category) => format!("Sell {} {} items", mission.target, CATEGORY_NAMES[category.min(5)]),
        MissionKind::ClaimDaily => "Claim your daily reward".to_string(),
        MissionKind::DealBuy => "Buy an item from Daily Deals".to_string(),
        MissionKind::SellAll => "Use Sell All or Quick Sell".to_string(),
        MissionKind::BuyUnits => format!("Buy {} items", mission.target),
        MissionKind::BuySpendCents => format!("Spend {} in the shop", money(mission.target)),
        MissionKind::CommonMonsterDrops => format!("Turn in {} common monster drops", mission.target),
        MissionKind::NetherMonsterDrops => format!("Turn in {} Nether monster drops", mission.target),
        MissionKind::RareMonsterDrops => format!("Turn in {} rare monster drops", mission.target),
    }
}

fn mission_progress_text(mission: &Mission, progress: u64) -> String {
    match mission.kind {
        MissionKind::EarnCents => format!("{} / {}", money(progress.min(mission.target)), money(mission.target)),
        _ => format!("{} / {}", progress.min(mission.target), mission.target),
    }
}

fn mission_icon(kind: MissionKind) -> &'static str {
    match kind {
        MissionKind::SellUnits => "minecraft:hopper",
        MissionKind::EarnCents => "minecraft:emerald",
        MissionKind::Variety => "minecraft:ender_chest",
        MissionKind::CategoryUnits(category) => {
            ["minecraft:iron_pickaxe", "minecraft:wheat", "minecraft:bone", "minecraft:oak_log", "minecraft:cod", "minecraft:saddle"][category.min(5)]
        }
        MissionKind::ClaimDaily => "minecraft:gold_nugget",
        MissionKind::DealBuy => "minecraft:name_tag",
        MissionKind::SellAll => "minecraft:barrel",
        MissionKind::BuyUnits => "minecraft:chest",
        MissionKind::BuySpendCents => "minecraft:gold_ingot",
        MissionKind::CommonMonsterDrops => "minecraft:rotten_flesh",
        MissionKind::NetherMonsterDrops => "minecraft:blaze_rod",
        MissionKind::RareMonsterDrops => "minecraft:phantom_membrane",
    }
}

#[derive(Clone, Copy, Default)]
struct PlayerStats {
    sold_cents: u64,
    spent_cents: u64,
    sold_units: u64,
    bought_units: u64,
    rewards_cents: u64,
    best_sale_cents: u64,
}

/// First catalogue index of each category (Miner, Farmer, Hunter, Woodcutter, Fisher, Adventurer), then the end.
fn category_bounds() -> [usize; 7] {
    let at = |id: &str| CATALOG.iter().position(|entry| entry.0 == id).unwrap_or(0);
    [
        0,
        at("minecraft:wheat_seeds"),
        at("minecraft:rotten_flesh"),
        at("minecraft:oak_log"),
        at("minecraft:cod"),
        at("minecraft:heart_of_the_sea"),
        CATALOG.len(),
    ]
}

fn category_of(index: usize) -> usize {
    let bounds = category_bounds();
    (1..6).filter(|category| index >= bounds[*category]).count().min(5)
}

/// The category that sells for a bonus on this UTC day.
fn featured_today(now: u64) -> usize {
    ((now / 86_400) % 6) as usize
}

/// A sell price with today's featured-category bonus added.
fn boosted_base(index: usize, base: u64, now: u64) -> u64 {
    let id = CATALOG[index].0;
    let market = market_adjusted_price(id, base, now);
    if category_of(index) == featured_today(now) {
        market.saturating_mul(100 + FEATURED_BONUS_PERCENT) / 100
    } else { market }
}

/// Today's contract: (catalogue index, units to sell, bonus in cents). Items come from Farmer to Fisher.
fn contract_today(now: u64) -> Option<(usize, u64, u64)> {
    let bounds = category_bounds();
    let (first, last) = (bounds[1], bounds[5]);
    if last <= first { return None; }
    let span = (last - first) as u64;
    let day = now / 86_400;
    let hash = day.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(7).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let index = first + ((hash >> 11) % span) as usize;
    let sell = CATALOG[index].2;
    if sell == 0 { return None; }
    let target = if sell < coins(5) { 64 } else if sell < coins(20) { 32 } else if sell < coins(60) { 16 } else { 4 };
    Some((index, target, sell.saturating_mul(target).saturating_mul(CONTRACT_BONUS_PERCENT) / 100))
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

/// Money for selling `units` of an item whose base price is `base` cents, when `recent` units were sold lately.
/// With dynamic pricing the unit price falls as base * S / (S + sold); this is the sum over the units sold.
fn proceeds_cents(base: u64, recent: f64, units: u64) -> u64 {
    let fixed = base.saturating_mul(units);
    if !DYNAMIC_PRICING { return fixed; }
    let total = base as f64 * SATURATION_UNITS * ((SATURATION_UNITS + recent + units as f64) / (SATURATION_UNITS + recent)).ln();
    (total.round().max(0.0) as u64).min(fixed)
}

fn unit_price_cents(base: u64, recent: f64) -> u64 {
    if !DYNAMIC_PRICING { return base; }
    ((base as f64 * SATURATION_UNITS) / (SATURATION_UNITS + recent)).round() as u64
}

fn modifier_percent(recent: f64) -> u64 {
    ((SATURATION_UNITS / (SATURATION_UNITS + recent)) * 100.0).round() as u64
}

/// Catalogue indices of today's deals.
fn deal_ids(now: u64) -> Vec<&'static str> {
    let first = CATALOG.iter().position(|entry| entry.0 == "minecraft:wheat_seeds");
    let last = CATALOG.iter().position(|entry| entry.0 == "minecraft:music_disc_cat");
    let (Some(first), Some(last)) = (first, last) else { return Vec::new(); };
    if last < first + DEAL_COUNT { return Vec::new(); }
    let span = (last - first + 1) as u64;
    let day = now / 86_400;
    let mut picks: Vec<usize> = Vec::new();
    let mut step = 0u64;
    while picks.len() < DEAL_COUNT && step < 1000 {
        let hash = day.wrapping_mul(2_654_435_761).wrapping_add(step.wrapping_mul(40_503)).wrapping_mul(2_246_822_519);
        let index = first + ((hash >> 7) % span) as usize;
        if !picks.contains(&index) {
            picks.push(index);
        }
        step += 1;
    }
    picks.into_iter().map(|index| CATALOG[index].0).collect()
}

fn is_deal_today(id: &str) -> bool {
    deal_ids(now_secs()).iter().any(|deal| *deal == id)
}

/// Global market refreshes every 12 hours. Each catalogue item receives a deterministic
/// market movement between -15% and +15%; it changes at the next UTC epoch boundary.
const MARKET_CYCLE_SECS: u64 = 12 * 60 * 60;
fn market_change_percent(index: usize, cycle: u64) -> i64 {
    let mut x = (index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ cycle.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 30; x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27; x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x % 31) as i64 - 15
}
fn market_adjusted_price(id: &str, base: u64, now: u64) -> u64 {
    let Some(index) = CATALOG.iter().position(|entry| entry.0 == id) else { return base; };
    let change = market_change_percent(index, now / MARKET_CYCLE_SECS);
    if change >= 0 { base.saturating_mul(100 + change as u64) / 100 }
    else { base.saturating_mul(100 - (-change) as u64) / 100 }
}

/// What the item costs to buy right now, including the 12-hour market and today's deal.
fn current_buy_cents(id: &str) -> u64 {
    let base = market_adjusted_price(id, buy_price_cents(id), now_secs());
    if is_deal_today(id) { base.saturating_mul(100 - DEAL_DISCOUNT_PERCENT) / 100 } else { base }
}

/// Finds a shop item (with its display name) by id in any category.
fn find_entry(id: &str) -> Option<(&'static str, &'static str)> {
    [
        Page::Blocks, Page::Ores, Page::Food, Page::Tools, Page::Combat, Page::Misc, Page::Redstone, Page::Enchanting,
        Page::Farmer, Page::Hunter, Page::Woodcutter, Page::Fisher, Page::Adventurer,
    ]
    .into_iter()
    .find_map(|page| category_entries(page).0.into_iter().find(|entry| entry.0 == id))
}

enum DataFile {
    Text(String),
    Missing,
    Unavailable,
}

// All access to the world data folder goes through these functions.
fn data_path(host: &dyn ServerHost, name: &str) -> Option<std::path::PathBuf> {
    if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        return None;
    }
    Some(host.world_dir().join(".sunrise-mod-data").join(MOD_ID).join(name))
}

fn read_data(host: &dyn ServerHost, name: &str) -> DataFile {
    let Some(path) = data_path(host, name) else { return DataFile::Unavailable; };
    match std::fs::read(&path) {
        Ok(bytes) => DataFile::Text(String::from_utf8_lossy(&bytes).into_owned()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => DataFile::Missing,
        Err(_) => DataFile::Unavailable,
    }
}

/// Written beside the file and renamed over it, so a crash never leaves half a wallet file.
fn write_data(host: &dyn ServerHost, name: &str, text: &str) -> bool {
    let Some(path) = data_path(host, name) else { return false; };
    let Some(dir) = path.parent() else { return false; };
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, text.as_bytes()).is_ok() && std::fs::rename(&tmp, &path).is_ok()
}

fn msg(template: &str, cents: u64) -> String {
    template.replace("%amount%", &money(cents))
}

fn catalog_entry(id: &str) -> Option<&'static (&'static str, u64, u64)> {
    CATALOG.iter().find(|entry| entry.0 == id)
}

/// Price of tools, weapons and armour by material. Smeltable metal gear is priced above its nugget value.
fn tier_buy_cents(id: &str) -> u64 {
    let name = id.rsplit(':').next().unwrap_or(id);
    let gear = ["_pickaxe", "_axe", "_shovel", "_hoe", "_sword", "_helmet", "_chestplate", "_leggings", "_boots"]
        .iter()
        .any(|suffix| name.ends_with(*suffix));
    if gear {
        if name.starts_with("netherite_") { return coins(600); }
        if name.starts_with("diamond_") { return coins(800); }
        if name.starts_with("golden_") { return coins(300); }
        if name.starts_with("iron_") { return coins(80); }
        if name.starts_with("stone_") { return coins(15); }
        if name.starts_with("wooden_") { return coins(10); }
        if name.starts_with("leather_") { return coins(40); }
    }
    DEFAULT_BUY_CENTS
}

fn buy_price_cents(id: &str) -> u64 {
    match catalog_entry(id) {
        Some(entry) => entry.1,
        None => tier_buy_cents(id),
    }
}

fn limit_for(id: &str) -> Option<u64> {
    LIMITS.iter().find(|entry| entry.0 == id).map(|entry| entry.1)
}

fn is_category(page: Page) -> bool {
    matches!(
        page,
        Page::Blocks | Page::Ores | Page::Food | Page::Tools | Page::Combat | Page::Misc | Page::Redstone
            | Page::Enchanting | Page::MobEggs | Page::Farmer | Page::Hunter | Page::Woodcutter | Page::Fisher | Page::Adventurer
    )
}

fn page_total(page: Page) -> usize {
    if page == Page::Prices { CATALOG.len() } else { category_entries(page).0.len() }
}

/// Resolves every sellable catalogue item to its registry key once, so a menu or a Sell All does not repeat it per stack.
fn price_table(host: &dyn Host) -> Vec<(usize, mod_api::ItemKey, u64)> {
    CATALOG
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            if entry.2 == 0 { return None; }
            let key = host.item_key(&Identifier::parse(entry.0).ok()?)?;
            Some((index, key, entry.2))
        })
        .collect()
}

fn lookup(table: &[(usize, mod_api::ItemKey, u64)], item: mod_api::ItemKey) -> Option<(usize, u64)> {
    table.iter().find(|entry| entry.1 == item).map(|entry| (entry.0, entry.2))
}

/// A plain item with no custom name, so it stacks with the same item found in the world.
fn plain_item(host: &dyn Host, id: &str) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(id).ok()?)?;
    ItemStack::new(key, 1)
}

/// "minecraft:iron_ingot" becomes "Iron Ingot".
fn pretty(id: &str) -> String {
    id.rsplit(':')
        .next()
        .unwrap_or(id)
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn with_lore(mut stack: ItemStack, lines: &[String]) -> ItemStack {
    let mut patch = mod_api::Compound::new();
    patch.insert(
        "minecraft:lore".into(),
        mod_api::Tag::List(lines.iter().map(|line| mod_api::Tag::String(line.as_str().into())).collect()),
    );
    let _ = stack.apply_components(&patch);
    stack
}

fn money(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

fn say(host: &mut dyn ServerHost, uuid: u128, line: String) {
    if let Some(player) = host.player(uuid) {
        let _ = player.tell(host, Text::literal(line));
    }
}

fn make_item(host: &dyn Host, id: &str, title: &str, lore: &[&str]) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(id).ok()?)?;
    let mut stack = ItemStack::new(key, 1)?;
    let mut patch = mod_api::Compound::new();
    patch.insert("minecraft:custom_name".into(), mod_api::Tag::String(title.into()));
    if !lore.is_empty() {
        patch.insert(
            "minecraft:lore".into(),
            mod_api::Tag::List(lore.iter().map(|line| mod_api::Tag::String((*line).into())).collect()),
        );
    }
    let _ = stack.apply_components(&patch);
    Some(stack)
}

fn put(host: &dyn Host, slots: &mut [Option<ItemStack>], slot: usize, id: &str, title: &str, lore: &[&str]) {
    if slot < slots.len() {
        slots[slot] = make_item(host, id, title, lore);
    }
}

// Deterministic unique XP per catalogue item. The catalogue's buy price defines
// its quality tier; index breaks ties so no two listed items share the same XP.
fn item_shop_xp(item_index: usize) -> u64 {
    let mut rank = 1u64;
    let (id, buy_price, _) = CATALOG[item_index];
    for (other_index, (other_id, other_price, _)) in CATALOG.iter().enumerate() {
        if *other_price < buy_price || (*other_price == buy_price && (other_index < item_index || (other_index == item_index && *other_id < id))) {
            rank += 1;
        }
    }
    rank
}

fn page_items(host: &dyn Host, page: Page, page_index: usize, balance_cents: u64, top: &[(usize, u64, u64)], history: &[String], dynamic: &[(&'static str, &'static str)], mine: &PlayerStats, shop_xp: (u64, u64)) -> Vec<Option<ItemStack>> {
    let mut slots = vec![None; 54];
    let filler = make_item(host, "minecraft:gray_stained_glass_pane", " ", &[]);
    for slot in 45..54 { slots[slot] = filler.clone(); }

    match page {
        Page::Home => {
            let wallet_line = format!("Your balance: {}", money(balance_cents));
            put(host, &mut slots, 4, "minecraft:gold_block", "Your Wallet", &[&wallet_line, "Your current shop balance"]);
            put(host, &mut slots, 20, "minecraft:emerald", "Buy Items", &["Browse items available from the shop"]);
            put(host, &mut slots, 22, "minecraft:chest", "Sell Items", &["Sell items directly to the shop"]);
            put(host, &mut slots, 31, "minecraft:book", "Item Prices", &["See what the shop buys and sells for"]);
            put(host, &mut slots, 40, "minecraft:compass", "Categories", &["Browse shop categories"]);
            put(host, &mut slots, 13, "minecraft:hopper", "Quick Sell", &["Sell everything the shop buys", "from your inventory right now"]);
            put(host, &mut slots, 29, "minecraft:nether_star", "Top Sellers", &["The most sold items so far"]);
            put(host, &mut slots, 33, "minecraft:name_tag", "Help", &["/shop /money /sellall /daily", "/deals /favourites /topsellers", "/history /mystats /contract /missions", "/shophelp"]);
            let special_line = format!("Featured today: {} (+{}% sell price)", CATEGORY_NAMES[featured_today(now_secs())], FEATURED_BONUS_PERCENT);
            put(host, &mut slots, 8, "minecraft:suspicious_stew", "Market Special", &[&special_line, "Changes every day (UTC)"]);
            put(host, &mut slots, 36, "minecraft:book", "My Stats", &["Your totals: sales, spending, rewards"]);
            put(host, &mut slots, 2, "minecraft:writable_book", "Daily Missions", &["Five tasks a day that pay cash"]);
            put(host, &mut slots, 11, "minecraft:gold_nugget", "Daily Reward", &["Claim once every 24 hours", "Playing on consecutive days pays more"]);
            put(host, &mut slots, 38, "minecraft:golden_apple", "Favourites", &["Your saved items for quick buying"]);
            put(host, &mut slots, 42, "minecraft:emerald", "Daily Deals", &["Three items at a discount today"]);
            put(host, &mut slots, 15, "minecraft:clock", "Transaction History", &["Your recent purchases and sales"]);
            put(host, &mut slots, 17, "minecraft:amethyst_shard", "Market Trends", &["Top 10 price drops and increases", "All item prices update every 12 hours"]);
            put(host, &mut slots, 44, "minecraft:nether_star", "VIP Pass", &["Permanent VIP membership", "View perks and purchase with shop money"]);
            put(host, &mut slots, 24, "minecraft:experience_bottle", "Shop XP Rewards", &["Earn XP by buying and selling items", "XP waits here until you click to claim"]);
            put(host, &mut slots, 27, "minecraft:amethyst_shard", "Shop Rank", &["Level up using your Shop XP", "View your rank and next milestone"]);
        }
        Page::Buy => {
            for (slot, id, name) in [
                (10usize, "minecraft:diamond", "Diamond"),
                (12, "minecraft:iron_ingot", "Iron Ingot"),
                (14, "minecraft:gold_ingot", "Gold Ingot"),
                (16, "minecraft:bread", "Bread"),
            ] {
                let price_line = format!("Price: {} each", money(current_buy_cents(id)));
                put(host, &mut slots, slot, id, name, &[&price_line, "Total = price x quantity"]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Sell => {
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
            put(host, &mut slots, 53, "minecraft:emerald_block", "Sell All", &["Sell all supported items"]);
        }
        Page::Quantity => {
            put(host, &mut slots, 10, "minecraft:paper", "Buy 1", &["Purchase 1 item"]);
            put(host, &mut slots, 12, "minecraft:paper", "Buy 4", &["Purchase 4 items"]);
            put(host, &mut slots, 14, "minecraft:paper", "Buy 8", &["Purchase 8 items"]);
            put(host, &mut slots, 16, "minecraft:paper", "Buy 16", &["Purchase 16 items"]);
            put(host, &mut slots, 29, "minecraft:paper", "Buy 32", &["Purchase 32 items"]);
            put(host, &mut slots, 33, "minecraft:paper", "Buy 64", &["Purchase 64 items"]);
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to item list"]);
        }
        Page::ShopRank => {
            // Rank is derived from earned Shop XP (claimed + pending), so no new save format is needed.
            let (pending, claimed) = shop_xp;
            let total = pending.saturating_add(claimed);
            let (rank, floor, next, icon) = if total >= 100_000 {
                ("Legendary Merchant", 100_000, 100_000, "minecraft:nether_star")
            } else if total >= 25_000 {
                ("Master Merchant", 25_000, 100_000, "minecraft:diamond")
            } else if total >= 5_000 {
                ("Expert Trader", 5_000, 25_000, "minecraft:emerald")
            } else if total >= 1_000 {
                ("Skilled Trader", 1_000, 5_000, "minecraft:gold_ingot")
            } else if total >= 100 {
                ("Apprentice", 100, 1_000, "minecraft:iron_ingot")
            } else {
                ("Newcomer", 0, 100, "minecraft:wooden_sword")
            };
            let total_line = format!("Total earned Shop XP: {}", total);
            let claimed_line = format!("Claimed: {} XP | Waiting: {} XP", claimed, pending);
            let progress_line = if next > floor {
                format!("Progress to next rank: {}/{} XP", total.saturating_sub(floor), next - floor)
            } else { "Maximum rank reached!".to_string() };
            put(host, &mut slots, 22, icon, rank, &[&total_line, &claimed_line, &progress_line, "Buy and sell items to earn Shop XP", "Claiming XP is still manual"]);
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Vip => {
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Balance => {
            let balance_text = format!("Current balance: {}", money(balance_cents));
            put(host, &mut slots, 22, "minecraft:gold_block", "Wallet", &[&balance_text, "Your current shop balance"]);
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Prices => {
            let visible: Vec<usize> = (10usize..44).filter(|s| s % 9 != 0 && s % 9 != 8).collect();
            let start = page_index.saturating_mul(visible.len());
            for (slot, entry) in visible.iter().zip(CATALOG.iter().skip(start).take(visible.len())) {
                let title = pretty(entry.0);
                let buy_line = format!("Buy price: {} each", money(market_adjusted_price(entry.0, entry.1, now_secs())));
                let sell_line = if entry.2 > 0 {
                    format!("Sell price: {} each", money(market_adjusted_price(entry.0, entry.2, now_secs())))
                } else {
                    "Not bought by the shop".to_string()
                };
                put(host, &mut slots, *slot, entry.0, &title, &[&buy_line, &sell_line]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
            if page_index > 0 {
                put(host, &mut slots, 45, "minecraft:paper", "Previous Page", &["Go to previous page"]);
            }
            if start + visible.len() < CATALOG.len() {
                put(host, &mut slots, 53, "minecraft:map", "Next Page", &["More items"]);
            }
        }
        Page::Missions => {
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Stats => {
            let sold_line = money(mine.sold_cents);
            let spent_line = money(mine.spent_cents);
            let rewards_line = money(mine.rewards_cents);
            let best_line = money(mine.best_sale_cents);
            let income = mine.sold_cents.saturating_add(mine.rewards_cents);
            let net_line = if income >= mine.spent_cents {
                format!("+{}", money(income - mine.spent_cents))
            } else {
                format!("-{}", money(mine.spent_cents - income))
            };
            let sold_units = format!("{} items", mine.sold_units);
            let bought_units = format!("{} items", mine.bought_units);
            put(host, &mut slots, 20, "minecraft:emerald", "Earned from Sales", &[&sold_line, &sold_units]);
            put(host, &mut slots, 22, "minecraft:gold_ingot", "Spent in the Shop", &[&spent_line, &bought_units]);
            put(host, &mut slots, 24, "minecraft:gold_nugget", "Rewards Collected", &[&rewards_line, "Daily rewards and contracts"]);
            put(host, &mut slots, 31, "minecraft:diamond", "Best Single Sale", &[&best_line]);
            put(host, &mut slots, 40, "minecraft:paper", "Net Result", &[&net_line, "Sales + rewards - spending"]);
            let first_sale = if mine.sold_units >= 1 { "Unlocked: First Sale" } else { "Locked: sell your first item" };
            let hundred_sales = if mine.sold_units >= 100 { "Unlocked: Seller (100 items)" } else { "Locked: sell 100 items" };
            let thousand_sales = if mine.sold_units >= 1000 { "Unlocked: Merchant (1,000 items)" } else { "Locked: sell 1,000 items" };
            let wealthy = if income >= coins(10000) { "Unlocked: Tycoon ($10,000 earned)" } else { "Locked: earn $10,000 total" };
            put(host, &mut slots, 11, "minecraft:wooden_pickaxe", "Achievement: First Sale", &[first_sale]);
            put(host, &mut slots, 13, "minecraft:iron_ingot", "Achievement: Seller", &[hundred_sales]);
            put(host, &mut slots, 15, "minecraft:gold_ingot", "Achievement: Merchant", &[thousand_sales]);
            put(host, &mut slots, 17, "minecraft:emerald", "Achievement: Tycoon", &[wealthy]);
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Favourites => {
            let visible: Vec<usize> = (10usize..44).filter(|s| s % 9 != 0 && s % 9 != 8).collect();
            if dynamic.is_empty() {
                put(host, &mut slots, 22, "minecraft:barrier", "No favourites yet", &["Open an item's quantity page", "and tap Add to Favourites."]);
            }
            for (slot, entry) in visible.iter().zip(dynamic.iter()) {
                let price_line = format!("Price: {} each", money(current_buy_cents(entry.0)));
                put(host, &mut slots, *slot, entry.0, entry.1, &[&price_line, "Click to choose a quantity"]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Deals => {
            if dynamic.is_empty() {
                put(host, &mut slots, 22, "minecraft:barrier", "No deals today", &["Check back tomorrow."]);
            }
            for (slot, entry) in [20usize, 22, 24].iter().zip(dynamic.iter()) {
                let today_line = format!("Today: {} each ({}% off)", money(current_buy_cents(entry.0)), DEAL_DISCOUNT_PERCENT);
                let normal_line = format!("Normal price: {}", money(buy_price_cents(entry.0)));
                put(host, &mut slots, *slot, entry.0, entry.1, &[&today_line, &normal_line, "New deals every day (UTC)"]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Market => {
            let cycle = now_secs() / MARKET_CYCLE_SECS;
            let mut movers: Vec<(usize, i64)> = (0..CATALOG.len()).map(|i| (i, market_change_percent(i, cycle))).collect();
            let mut gainers = movers.clone();
            gainers.sort_by(|a,b| b.1.cmp(&a.1));
            movers.sort_by(|a,b| a.1.cmp(&b.1));
            let left_slots = [10usize,11,12,13,14,19,20,21,22,23];
            let right_slots = [28usize,29,30,31,32,37,38,39,40,41];
            for (rank, (slot, (idx, change))) in left_slots.iter().zip(movers.iter()).enumerate() {
                let entry = &CATALOG[*idx];
                let title = format!("#{} {}", rank+1, pretty(entry.0));
                let line = format!("Market drop: {}%", change);
                let price = format!("Current buy: {}", money(market_adjusted_price(entry.0, entry.1, now_secs())));
                put(host, &mut slots, *slot, entry.0, &title, &[&line, &price]);
            }
            for (rank, (slot, (idx, change))) in right_slots.iter().zip(gainers.iter()).enumerate() {
                let entry = &CATALOG[*idx];
                let title = format!("#{} {}", rank+1, pretty(entry.0));
                let line = format!("Price increase: +{}%", change);
                let price = format!("Current buy: {}", money(market_adjusted_price(entry.0, entry.1, now_secs())));
                put(host, &mut slots, *slot, entry.0, &title, &[&line, &price]);
            }
            put(host, &mut slots, 4, "minecraft:clock", "12-Hour Market", &["Prices refresh every 12 hours", "Left: Top 10 price drops", "Right: Top 10 price increases"]);
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::History => {
            let history_slots = [10usize, 11, 12, 13, 14, 15, 16, 19, 20, 21, 22, 23, 24, 25];
            if history.is_empty() {
                put(host, &mut slots, 22, "minecraft:barrier", "No transactions yet", &["Buy or sell something", "and it will show here."]);
            }
            for (slot, line) in history_slots.iter().zip(history.iter()) {
                put(host, &mut slots, *slot, "minecraft:paper", line, &["Most recent first"]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::TopSellers => {
            let top_slots = [10usize, 11, 12, 13, 14, 19, 20, 21, 22, 23];
            if top.is_empty() {
                put(host, &mut slots, 22, "minecraft:barrier", "No sales recorded", &["Nobody has sold anything yet", "since the server started."]);
            }
            for (rank, (slot, sale)) in top_slots.iter().zip(top.iter()).enumerate() {
                let entry = &CATALOG[sale.0];
                let title = format!("#{} {}", rank + 1, pretty(entry.0));
                let units_line = format!("Units sold: {}", sale.1);
                let paid_line = format!("Total paid out: {}", money(sale.2));
                let price_line = format!("Unit price: {}", money(entry.2));
                put(host, &mut slots, *slot, entry.0, &title, &[&units_line, &paid_line, &price_line]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Categories => {
            for (slot, id, name, lore) in [
                (11usize, "minecraft:bricks", "Blocks", "Browse building blocks"),
                (13, "minecraft:raw_iron", "Ores", "Browse ores and minerals"),
                (15, "minecraft:bread", "Food", "Browse food"),
                (17, "minecraft:iron_pickaxe", "Tools", "Browse tools"),
                (20, "minecraft:iron_sword", "Combat", "Browse combat items"),
                (22, "minecraft:ender_pearl", "Misc", "Browse miscellaneous items"),
                (24, "minecraft:wheat", "Farmer", "Crops and farming items"),
                (29, "minecraft:rotten_flesh", "Hunter", "Mob loot and drops"),
                (31, "minecraft:oak_log", "Woodcutter", "Logs and saplings"),
                (33, "minecraft:fishing_rod", "Fisher", "Fish and fishing items"),
                (38, "minecraft:saddle", "Adventurer", "Rare finds and treasure"),
                (40, "minecraft:redstone", "Redstone", "Redstone components and automation"),
                (42, "minecraft:enchanting_table", "Enchanting Items", "Books, lapis and enchanting equipment"),
                (44, "minecraft:creeper_spawn_egg", "Mob Spawn Eggs", "Naturally spawning hostile mobs"),
            ] {
                put(host, &mut slots, slot, id, name, &[lore]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to shop"]);
        }
        Page::Blocks | Page::Ores | Page::Food | Page::Tools | Page::Combat | Page::Misc
        | Page::Redstone | Page::Enchanting | Page::MobEggs | Page::Farmer | Page::Hunter | Page::Woodcutter | Page::Fisher | Page::Adventurer => {
            let (entries, _) = category_entries(page);
            let visible: Vec<usize> = (10usize..44).filter(|s| s % 9 != 0 && s % 9 != 8).collect();
            let start = page_index.saturating_mul(visible.len());
            for (slot, (id, name)) in visible.iter().zip(entries.iter().skip(start).take(visible.len())) {
                let price_line = format!("Price: {} each", money(current_buy_cents(id)));
                let xp_line = match CATALOG.iter().position(|entry| entry.0 == *id) {
                    Some(index) => format!("Shop XP: {} per item", item_shop_xp(index)),
                    None => "Shop XP: unavailable".to_string(),
                };
                put(host, &mut slots, *slot, id, name, &[&price_line, &xp_line, "XP is stored until you claim it", "Total = price x quantity"]);
            }
            put(host, &mut slots, 49, "minecraft:arrow", "Back", &["Return to categories"]);
            if page_index > 0 {
                put(host, &mut slots, 45, "minecraft:paper", "Previous Page", &["Go to previous page"]);
            }
            if start + visible.len() < entries.len() {
                put(host, &mut slots, 53, "minecraft:map", "Next Page", &["More items"]);
            }
        }
    }
    slots
}

fn category_entries(page: Page) -> (Vec<(&'static str, &'static str)>, ()) {
    let entries = match page {
        Page::Blocks => vec![
            ("minecraft:stone", "Stone"), ("minecraft:cobblestone", "Cobblestone"),
            ("minecraft:deepslate", "Deepslate"), ("minecraft:cobbled_deepslate", "Cobbled Deepslate"),
            ("minecraft:granite", "Granite"), ("minecraft:diorite", "Diorite"),
            ("minecraft:andesite", "Andesite"), ("minecraft:oak_planks", "Oak Planks"),
            ("minecraft:spruce_planks", "Spruce Planks"), ("minecraft:birch_planks", "Birch Planks"),
            ("minecraft:jungle_planks", "Jungle Planks"), ("minecraft:acacia_planks", "Acacia Planks"),
            ("minecraft:dark_oak_planks", "Dark Oak Planks"), ("minecraft:mangrove_planks", "Mangrove Planks"),
            ("minecraft:cherry_planks", "Cherry Planks"), ("minecraft:bamboo_planks", "Bamboo Planks"),
            ("minecraft:glass", "Glass"), ("minecraft:bricks", "Bricks"),
            ("minecraft:stone_bricks", "Stone Bricks"), ("minecraft:moss_block", "Moss Block"),
            ("minecraft:dirt", "Dirt"), ("minecraft:grass_block", "Grass Block"),
            ("minecraft:sand", "Sand"), ("minecraft:gravel", "Gravel"),
            ("minecraft:oak_log", "Oak Log"), ("minecraft:glass_pane", "Glass Pane"),
            ("minecraft:obsidian", "Obsidian"), ("minecraft:terracotta", "Terracotta"),
            ("minecraft:crying_obsidian", "Crying Obsidian"), ("minecraft:amethyst_block", "Amethyst Block"),
            ("minecraft:copper_block", "Copper Block"), ("minecraft:prismarine_shard", "Prismarine Shard"),
            ("minecraft:tuff", "Tuff"),
            ("minecraft:calcite", "Calcite"),
            ("minecraft:dripstone_block", "Dripstone Block"),
            ("minecraft:pointed_dripstone", "Pointed Dripstone"),
            ("minecraft:basalt", "Basalt"),
            ("minecraft:blackstone", "Blackstone"),
            ("minecraft:end_stone", "End Stone"),
            ("minecraft:purpur_block", "Purpur Block"),
            ("minecraft:soul_sand", "Soul Sand"),
            ("minecraft:soul_soil", "Soul Soil"),
            ("minecraft:glowstone", "Glowstone"),
            ("minecraft:shroomlight", "Shroomlight"),
        ],
        Page::Ores => vec![
            ("minecraft:coal", "Coal"), ("minecraft:raw_iron", "Raw Iron"),
            ("minecraft:raw_gold", "Raw Gold"), ("minecraft:raw_copper", "Raw Copper"),
            ("minecraft:iron_ingot", "Iron Ingot"), ("minecraft:gold_ingot", "Gold Ingot"),
            ("minecraft:copper_ingot", "Copper Ingot"), ("minecraft:diamond", "Diamond"),
            ("minecraft:emerald", "Emerald"), ("minecraft:lapis_lazuli", "Lapis Lazuli"),
            ("minecraft:redstone", "Redstone"), ("minecraft:quartz", "Nether Quartz"),
            ("minecraft:amethyst_shard", "Amethyst Shard"), ("minecraft:netherite_scrap", "Netherite Scrap"),
            ("minecraft:netherite_ingot", "Netherite Ingot"), ("minecraft:ancient_debris", "Ancient Debris"),
            ("minecraft:coal_block", "Coal Block"), ("minecraft:iron_block", "Iron Block"),
            ("minecraft:gold_block", "Gold Block"), ("minecraft:diamond_block", "Diamond Block"),
            ("minecraft:nether_gold_ore", "Nether Gold Ore"), ("minecraft:copper_ore", "Copper Ore"),
            ("minecraft:deepslate_iron_ore", "Deepslate Iron Ore"), ("minecraft:deepslate_diamond_ore", "Deepslate Diamond Ore"),
            ("minecraft:gold_nugget", "Gold Nugget"), ("minecraft:iron_nugget", "Iron Nugget"),
            ("minecraft:raw_copper_block", "Raw Copper Block"), ("minecraft:prismarine_crystals", "Prismarine Crystals"),
            ("minecraft:netherite_block", "Netherite Block"), ("minecraft:emerald_block", "Emerald Block"),
            ("minecraft:gold_ore", "Gold Ore"),
            ("minecraft:deepslate_gold_ore", "Deepslate Gold Ore"),
            ("minecraft:lapis_ore", "Lapis Ore"),
            ("minecraft:deepslate_lapis_ore", "Deepslate Lapis Ore"),
            ("minecraft:redstone_ore", "Redstone Ore"),
            ("minecraft:deepslate_redstone_ore", "Deepslate Redstone Ore"),
            ("minecraft:emerald_ore", "Emerald Ore"),
            ("minecraft:deepslate_emerald_ore", "Deepslate Emerald Ore"),
            ("minecraft:nether_quartz_ore", "Nether Quartz Ore"),
            ("minecraft:glowstone_dust", "Glowstone Dust"),
        ],
        Page::Food => vec![
            ("minecraft:apple", "Apple"), ("minecraft:golden_apple", "Golden Apple"),
            ("minecraft:enchanted_golden_apple", "Enchanted Golden Apple"),
            ("minecraft:bread", "Bread"), ("minecraft:carrot", "Carrot"),
            ("minecraft:golden_carrot", "Golden Carrot"), ("minecraft:potato", "Potato"),
            ("minecraft:baked_potato", "Baked Potato"), ("minecraft:poisonous_potato", "Poisonous Potato"),
            ("minecraft:beetroot", "Beetroot"), ("minecraft:beetroot_soup", "Beetroot Soup"),
            ("minecraft:mushroom_stew", "Mushroom Stew"), ("minecraft:suspicious_stew", "Suspicious Stew"),
            ("minecraft:beef", "Raw Beef"), ("minecraft:cooked_beef", "Cooked Beef"),
            ("minecraft:porkchop", "Raw Porkchop"), ("minecraft:cooked_porkchop", "Cooked Porkchop"),
            ("minecraft:chicken", "Raw Chicken"), ("minecraft:cooked_chicken", "Cooked Chicken"),
            ("minecraft:mutton", "Raw Mutton"), ("minecraft:cooked_mutton", "Cooked Mutton"),
            ("minecraft:rabbit", "Raw Rabbit"), ("minecraft:cooked_rabbit", "Cooked Rabbit"),
            ("minecraft:rabbit_stew", "Rabbit Stew"), ("minecraft:cod", "Raw Cod"),
            ("minecraft:cooked_cod", "Cooked Cod"), ("minecraft:salmon", "Raw Salmon"),
            ("minecraft:cooked_salmon", "Cooked Salmon"), ("minecraft:tropical_fish", "Tropical Fish"),
            ("minecraft:pufferfish", "Pufferfish"), ("minecraft:rotten_flesh", "Rotten Flesh"),
            ("minecraft:spider_eye", "Spider Eye"), ("minecraft:melon_slice", "Melon Slice"),
            ("minecraft:sweet_berries", "Sweet Berries"), ("minecraft:glow_berries", "Glow Berries"),
            ("minecraft:dried_kelp", "Dried Kelp"), ("minecraft:chorus_fruit", "Chorus Fruit"),
            ("minecraft:cookie", "Cookie"), ("minecraft:cake", "Cake"),
            ("minecraft:pumpkin_pie", "Pumpkin Pie"), ("minecraft:honey_bottle", "Honey Bottle"),
            ("minecraft:melon", "Melon"),
        ],
        Page::Tools => vec![
            ("minecraft:wooden_pickaxe", "Wooden Pickaxe"), ("minecraft:stone_pickaxe", "Stone Pickaxe"),
            ("minecraft:iron_pickaxe", "Iron Pickaxe"), ("minecraft:golden_pickaxe", "Golden Pickaxe"),
            ("minecraft:diamond_pickaxe", "Diamond Pickaxe"), ("minecraft:netherite_pickaxe", "Netherite Pickaxe"),
            ("minecraft:iron_axe", "Iron Axe"), ("minecraft:diamond_axe", "Diamond Axe"),
            ("minecraft:iron_shovel", "Iron Shovel"), ("minecraft:diamond_shovel", "Diamond Shovel"),
            ("minecraft:iron_hoe", "Iron Hoe"), ("minecraft:diamond_hoe", "Diamond Hoe"),
            ("minecraft:shears", "Shears"), ("minecraft:fishing_rod", "Fishing Rod"),
            ("minecraft:flint_and_steel", "Flint and Steel"), ("minecraft:compass", "Compass"),
            ("minecraft:clock", "Clock"), ("minecraft:lead", "Lead"),
            ("minecraft:brush", "Brush"), ("minecraft:spyglass", "Spyglass"),
            ("minecraft:stone_axe", "Stone Axe"), ("minecraft:stone_hoe", "Stone Hoe"),
            ("minecraft:golden_axe", "Golden Axe"), ("minecraft:wooden_shovel", "Wooden Shovel"),
            ("minecraft:stone_shovel", "Stone Shovel"), ("minecraft:golden_shovel", "Golden Shovel"),
            ("minecraft:netherite_axe", "Netherite Axe"), ("minecraft:netherite_shovel", "Netherite Shovel"),
        ],
        Page::Combat => vec![
            ("minecraft:wooden_sword", "Wooden Sword"), ("minecraft:stone_sword", "Stone Sword"),
            ("minecraft:iron_sword", "Iron Sword"), ("minecraft:golden_sword", "Golden Sword"),
            ("minecraft:diamond_sword", "Diamond Sword"), ("minecraft:netherite_sword", "Netherite Sword"),
            ("minecraft:shield", "Shield"), ("minecraft:bow", "Bow"),
            ("minecraft:crossbow", "Crossbow"), ("minecraft:arrow", "Arrow"),
            ("minecraft:spectral_arrow", "Spectral Arrow"), ("minecraft:trident", "Trident"),
            ("minecraft:wind_charge", "Wind Charge"), ("minecraft:mace", "Mace"),
            ("minecraft:leather_helmet", "Leather Helmet"), ("minecraft:iron_helmet", "Iron Helmet"),
            ("minecraft:diamond_helmet", "Diamond Helmet"), ("minecraft:iron_chestplate", "Iron Chestplate"),
            ("minecraft:iron_leggings", "Iron Leggings"), ("minecraft:iron_boots", "Iron Boots"),
        ],
        Page::Misc => vec![
            ("minecraft:ender_pearl", "Ender Pearl"), ("minecraft:ender_eye", "Eye of Ender"),
            ("minecraft:torch", "Torch"), ("minecraft:lantern", "Lantern"),
            ("minecraft:bucket", "Bucket"), ("minecraft:water_bucket", "Water Bucket"),
            ("minecraft:lava_bucket", "Lava Bucket"), ("minecraft:chest", "Chest"),
            ("minecraft:ender_chest", "Ender Chest"), ("minecraft:shulker_box", "Shulker Box"),
            ("minecraft:hopper", "Hopper"), ("minecraft:crafting_table", "Crafting Table"),
            ("minecraft:furnace", "Furnace"), ("minecraft:anvil", "Anvil"),
            ("minecraft:book", "Book"), ("minecraft:paper", "Paper"),
            ("minecraft:name_tag", "Name Tag"), ("minecraft:saddle", "Saddle"),
            ("minecraft:firework_rocket", "Firework Rocket"), ("minecraft:experience_bottle", "Bottle o' Enchanting"),
            ("minecraft:slime_ball", "Slimeball"), ("minecraft:gunpowder", "Gunpowder"),
            ("minecraft:string", "String"), ("minecraft:bone", "Bone"),
            ("minecraft:leather", "Leather"), ("minecraft:feather", "Feather"),
            ("minecraft:flint", "Flint"), ("minecraft:clay_ball", "Clay Ball"),
        ],
        Page::MobEggs => vec![
            ("minecraft:zombie_spawn_egg", "Zombie Spawn Egg"),
            ("minecraft:skeleton_spawn_egg", "Skeleton Spawn Egg"),
            ("minecraft:creeper_spawn_egg", "Creeper Spawn Egg"),
            ("minecraft:spider_spawn_egg", "Spider Spawn Egg"),
            ("minecraft:cave_spider_spawn_egg", "Cave Spider Spawn Egg"),
            ("minecraft:witch_spawn_egg", "Witch Spawn Egg"),
            ("minecraft:slime_spawn_egg", "Slime Spawn Egg"),
            ("minecraft:enderman_spawn_egg", "Enderman Spawn Egg"),
            ("minecraft:drowned_spawn_egg", "Drowned Spawn Egg"),
            ("minecraft:husk_spawn_egg", "Husk Spawn Egg"),
            ("minecraft:stray_spawn_egg", "Stray Spawn Egg"),
            ("minecraft:phantom_spawn_egg", "Phantom Spawn Egg"),
            ("minecraft:silverfish_spawn_egg", "Silverfish Spawn Egg"),
            ("minecraft:endermite_spawn_egg", "Endermite Spawn Egg"),
            ("minecraft:blaze_spawn_egg", "Blaze Spawn Egg"),
            ("minecraft:wither_skeleton_spawn_egg", "Wither Skeleton Spawn Egg"),
            ("minecraft:guardian_spawn_egg", "Guardian Spawn Egg"),
            ("minecraft:evoker_spawn_egg", "Evoker Spawn Egg"),
            ("minecraft:vindicator_spawn_egg", "Vindicator Spawn Egg"),
            ("minecraft:pillager_spawn_egg", "Pillager Spawn Egg"),
            ("minecraft:ravager_spawn_egg", "Ravager Spawn Egg"),
            ("minecraft:bogged_spawn_egg", "Bogged Spawn Egg"),
            ("minecraft:breeze_spawn_egg", "Breeze Spawn Egg"),
        ],
        Page::Enchanting => vec![
            ("minecraft:lapis_lazuli", "Lapis Lazuli"),
            ("minecraft:book", "Book"),
            ("minecraft:bookshelf", "Bookshelf"),
            ("minecraft:enchanting_table", "Enchanting Table"),
            ("minecraft:anvil", "Anvil"),
            ("minecraft:grindstone", "Grindstone"),
            ("minecraft:experience_bottle", "Bottle o' Enchanting"),
            ("minecraft:obsidian", "Obsidian"),
            ("minecraft:diamond", "Diamond"),
        ],
        Page::Redstone => vec![
            ("minecraft:redstone", "Redstone Dust"), ("minecraft:redstone_block", "Redstone Block"),
            ("minecraft:redstone_torch", "Redstone Torch"), ("minecraft:repeater", "Repeater"),
            ("minecraft:comparator", "Comparator"), ("minecraft:piston", "Piston"),
            ("minecraft:sticky_piston", "Sticky Piston"), ("minecraft:observer", "Observer"),
            ("minecraft:dispenser", "Dispenser"), ("minecraft:dropper", "Dropper"),
            ("minecraft:hopper", "Hopper"), ("minecraft:target", "Target Block"),
            ("minecraft:lever", "Lever"), ("minecraft:daylight_detector", "Daylight Detector"),
            ("minecraft:redstone_lamp", "Redstone Lamp"), ("minecraft:tripwire_hook", "Tripwire Hook"),
            ("minecraft:stone_button", "Stone Button"), ("minecraft:stone_pressure_plate", "Stone Pressure Plate"),
            ("minecraft:lightning_rod", "Lightning Rod"), ("minecraft:rail", "Rail"),
            ("minecraft:powered_rail", "Powered Rail"), ("minecraft:detector_rail", "Detector Rail"),
            ("minecraft:activator_rail", "Activator Rail"), ("minecraft:tnt", "TNT"),
            ("minecraft:sculk_sensor", "Sculk Sensor"),
            ("minecraft:calibrated_sculk_sensor", "Calibrated Sculk Sensor"),
            ("minecraft:crafter", "Crafter"), ("minecraft:copper_bulb", "Copper Bulb"),
            ("minecraft:trapped_chest", "Trapped Chest"), ("minecraft:note_block", "Note Block"),
        ],
        Page::Farmer => vec![
            ("minecraft:wheat_seeds", "Wheat Seeds"), ("minecraft:wheat", "Wheat"),
            ("minecraft:carrot", "Carrot"), ("minecraft:potato", "Potato"),
            ("minecraft:beetroot_seeds", "Beetroot Seeds"), ("minecraft:beetroot", "Beetroot"),
            ("minecraft:sugar_cane", "Sugar Cane"), ("minecraft:bamboo", "Bamboo"),
            ("minecraft:cactus", "Cactus"), ("minecraft:pumpkin", "Pumpkin"),
            ("minecraft:melon_slice", "Melon Slice"), ("minecraft:nether_wart", "Nether Wart"),
            ("minecraft:cocoa_beans", "Cocoa Beans"), ("minecraft:kelp", "Kelp"),
            ("minecraft:sweet_berries", "Sweet Berries"), ("minecraft:melon_seeds", "Melon Seeds"),
            ("minecraft:pumpkin_seeds", "Pumpkin Seeds"), ("minecraft:hay_block", "Hay Bale"),
            ("minecraft:bee_nest", "Bee Nest"), ("minecraft:honeycomb", "Honeycomb"),
            ("minecraft:sea_pickle", "Sea Pickle"),
            ("minecraft:mangrove_propagule", "Mangrove Propagule"),
            ("minecraft:torchflower_seeds", "Torchflower Seeds"),
            ("minecraft:pitcher_pod", "Pitcher Pod"),
            ("minecraft:pink_petals", "Pink Petals"),
            ("minecraft:moss_block", "Moss Block"),
            ("minecraft:big_dripleaf", "Big Dripleaf"),
            ("minecraft:small_dripleaf", "Small Dripleaf"),
            ("minecraft:spore_blossom", "Spore Blossom"),
            ("minecraft:lily_pad", "Lily Pad"),
            ("minecraft:vine", "Vine"),
            ("minecraft:brown_mushroom", "Brown Mushroom"),
            ("minecraft:red_mushroom", "Red Mushroom"),
            ("minecraft:warped_fungus", "Warped Fungus"),
            ("minecraft:crimson_fungus", "Crimson Fungus"),
        ],
        Page::Hunter => vec![
            ("minecraft:rotten_flesh", "Rotten Flesh"), ("minecraft:bone", "Bone"),
            ("minecraft:bone_block", "Bone Block"), ("minecraft:string", "String"),
            ("minecraft:spider_eye", "Spider Eye"), ("minecraft:gunpowder", "Gunpowder"),
            ("minecraft:ender_pearl", "Ender Pearl"), ("minecraft:slime_ball", "Slimeball"),
            ("minecraft:slime_block", "Slime Block"), ("minecraft:blaze_rod", "Blaze Rod"),
            ("minecraft:ghast_tear", "Ghast Tear"), ("minecraft:magma_cream", "Magma Cream"),
            ("minecraft:leather", "Leather"), ("minecraft:feather", "Feather"),
            ("minecraft:shulker_shell", "Shulker Shell"), ("minecraft:phantom_membrane", "Phantom Membrane"), ("minecraft:rabbit_foot", "Rabbit Foot"),
            ("minecraft:blaze_powder", "Blaze Powder"), ("minecraft:nautilus_shell", "Nautilus Shell"),
            ("minecraft:wither_skeleton_skull", "Wither Skeleton Skull"),
            ("minecraft:skeleton_skull", "Skeleton Skull"),
            ("minecraft:creeper_head", "Creeper Head"),
            ("minecraft:piglin_head", "Piglin Head"),
            ("minecraft:dragon_head", "Dragon Head"),
            ("minecraft:rabbit_hide", "Rabbit Hide"),
            ("minecraft:armadillo_scute", "Armadillo Scute"),
            ("minecraft:breeze_rod", "Breeze Rod"),
            ("minecraft:wind_charge", "Wind Charge"),
            ("minecraft:trial_key", "Trial Key"),
            ("minecraft:ominous_trial_key", "Ominous Trial Key"),
            ("minecraft:ominous_bottle", "Ominous Bottle"),
        ],
        Page::Woodcutter => vec![
            ("minecraft:oak_log", "Oak Log"), ("minecraft:birch_log", "Birch Log"),
            ("minecraft:spruce_log", "Spruce Log"), ("minecraft:jungle_log", "Jungle Log"),
            ("minecraft:acacia_log", "Acacia Log"), ("minecraft:dark_oak_log", "Dark Oak Log"),
            ("minecraft:mangrove_log", "Mangrove Log"), ("minecraft:cherry_log", "Cherry Log"),
            ("minecraft:oak_sapling", "Oak Sapling"), ("minecraft:birch_sapling", "Birch Sapling"),
            ("minecraft:spruce_sapling", "Spruce Sapling"), ("minecraft:jungle_sapling", "Jungle Sapling"),
            ("minecraft:acacia_sapling", "Acacia Sapling"), ("minecraft:dark_oak_sapling", "Dark Oak Sapling"),
            ("minecraft:oak_leaves", "Oak Leaves"), ("minecraft:spruce_leaves", "Spruce Leaves"),
            ("minecraft:azalea", "Azalea"), ("minecraft:flowering_azalea", "Flowering Azalea"),
            ("minecraft:stick", "Stick"),
            ("minecraft:cherry_sapling", "Cherry Sapling"),
            ("minecraft:azalea_leaves", "Azalea Leaves"),
            ("minecraft:flowering_azalea_leaves", "Flowering Azalea Leaves"),
            ("minecraft:mangrove_roots", "Mangrove Roots"),
            ("minecraft:muddy_mangrove_roots", "Muddy Mangrove Roots"),
            ("minecraft:bamboo_block", "Bamboo Block"),
            ("minecraft:stripped_oak_log", "Stripped Oak Log"),
            ("minecraft:stripped_spruce_log", "Stripped Spruce Log"),
            ("minecraft:stripped_birch_log", "Stripped Birch Log"),
            ("minecraft:stripped_jungle_log", "Stripped Jungle Log"),
            ("minecraft:stripped_acacia_log", "Stripped Acacia Log"),
            ("minecraft:stripped_dark_oak_log", "Stripped Dark Oak Log"),
            ("minecraft:stripped_mangrove_log", "Stripped Mangrove Log"),
            ("minecraft:stripped_cherry_log", "Stripped Cherry Log"),
        ],
        Page::Fisher => vec![
            ("minecraft:cod", "Cod"), ("minecraft:salmon", "Salmon"),
            ("minecraft:pufferfish", "Pufferfish"), ("minecraft:tropical_fish", "Tropical Fish"),
            ("minecraft:ink_sac", "Ink Sac"), ("minecraft:glow_ink_sac", "Glow Ink Sac"),
            ("minecraft:nautilus_shell", "Nautilus Shell"), ("minecraft:turtle_scute", "Turtle Scute"),
            ("minecraft:prismarine_shard", "Prismarine Shard"), ("minecraft:prismarine_crystals", "Prismarine Crystals"),
            ("minecraft:angler_pottery_sherd", "Angler Pottery Sherd"),
            ("minecraft:snort_pottery_sherd", "Snort Pottery Sherd"),
            ("minecraft:shelter_pottery_sherd", "Shelter Pottery Sherd"),
            ("minecraft:blade_pottery_sherd", "Blade Pottery Sherd"),
            ("minecraft:heart_pottery_sherd", "Heart Pottery Sherd"),
            ("minecraft:flow_pottery_sherd", "Flow Pottery Sherd"),
            ("minecraft:guster_pottery_sherd", "Guster Pottery Sherd"),
        ],
        Page::Adventurer => vec![
            ("minecraft:heart_of_the_sea", "Heart of the Sea"), ("minecraft:saddle", "Saddle"),
            ("minecraft:name_tag", "Name Tag"), ("minecraft:iron_horse_armor", "Iron Horse Armor"),
            ("minecraft:golden_horse_armor", "Golden Horse Armor"), ("minecraft:diamond_horse_armor", "Diamond Horse Armor"),
            ("minecraft:sponge", "Sponge"), ("minecraft:echo_shard", "Echo Shard"),
            ("minecraft:music_disc_13", "Music Disc 13"), ("minecraft:music_disc_cat", "Music Disc Cat"),
            ("minecraft:elytra", "Elytra"), ("minecraft:totem_of_undying", "Totem of Undying"),
            ("minecraft:dragon_breath", "Dragon Breath"),
            ("minecraft:music_disc_blocks", "Music Disc Blocks"),
            ("minecraft:music_disc_chirp", "Music Disc Chirp"),
            ("minecraft:music_disc_far", "Music Disc Far"),
            ("minecraft:music_disc_mall", "Music Disc Mall"),
            ("minecraft:music_disc_mellohi", "Music Disc Mellohi"),
            ("minecraft:music_disc_stal", "Music Disc Stal"),
            ("minecraft:music_disc_strad", "Music Disc Strad"),
            ("minecraft:music_disc_ward", "Music Disc Ward"),
            ("minecraft:music_disc_11", "Music Disc 11"),
            ("minecraft:music_disc_wait", "Music Disc Wait"),
            ("minecraft:music_disc_otherside", "Music Disc Otherside"),
            ("minecraft:music_disc_5", "Music Disc 5"),
            ("minecraft:music_disc_pigstep", "Music Disc Pigstep"),
            ("minecraft:music_disc_relic", "Music Disc Relic"),
            ("minecraft:music_disc_creator", "Music Disc Creator"),
            ("minecraft:music_disc_precipice", "Music Disc Precipice"),
            ("minecraft:goat_horn", "Goat Horn"),
            ("minecraft:recovery_compass", "Recovery Compass"),
            ("minecraft:sniffer_egg", "Sniffer Egg"),
        ],
        _ => Vec::new(),
    };
    (entries, ())
}

impl Shared {
    fn open(&self, host: &mut dyn ServerHost, uuid: u128, page: Page) {
        self.open_page(host, uuid, page, 0);
    }

    fn open_page(&self, host: &mut dyn ServerHost, uuid: u128, page: Page, page_index: usize) {
        let balance_cents = self.balance_cents(uuid);
        let top = if page == Page::TopSellers { self.top_sellers() } else { Vec::new() };
        let history = if page == Page::History { self.history_of(uuid) } else { Vec::new() };
        let dynamic = if page == Page::Favourites || page == Page::Deals { self.entries_of(page, uuid) } else { Vec::new() };
        let mine = self.stats_of(uuid);
        let shop_xp = self.shop_xp_of(uuid);
        let mut items = page_items(host, page, page_index, balance_cents, &top, &history, &dynamic, &mine, shop_xp);
        if page == Page::Vip {
            if self.has_vip(uuid) {
                put(host, &mut items, 22, "minecraft:nether_star", "VIP Pass: ACTIVE", &["Permanent membership", "15% shop purchase discount", "25% extra selling income", "50% extra daily reward", "25% extra mission payouts", "50% extra daily contract payout", "VIP benefits are permanent and saved with this world"]);
            } else {
                let price_line = format!("Price: {}", money(VIP_PASS_PRICE_CENTS));
                put(host, &mut items, 22, "minecraft:nether_star", "Buy VIP Pass", &[&price_line, "Permanent membership", "15% shop purchase discount", "25% extra selling income", "50% extra daily reward", "25% extra mission payouts", "50% extra daily contract payout", "Click to purchase with shop money"]);
            }
        }
        if page == Page::Home {
            let (pending_xp, claimed_xp) = self.shop_xp_of(uuid);
            let xp_pending_line = format!("Available to claim: {} XP", pending_xp);
            let xp_claimed_line = format!("Total claimed: {} XP", claimed_xp);
            put(host, &mut items, 24, "minecraft:experience_bottle", "Claim Shop XP", &[&xp_pending_line, &xp_claimed_line, "Click to collect your stored XP", "Earned from successful buys and sales"]);
            let (contract_icon, contract_lines) = self.contract_lines(uuid);
            let refs: Vec<&str> = contract_lines.iter().map(|line| line.as_str()).collect();
            put(host, &mut items, 6, contract_icon, "Daily Contract", &refs);
        }
        if page == Page::Missions {
            put(host, &mut items, 4, "minecraft:iron_sword", "Monster Hunt Missions", &["Turn in monster drops through Sell", "Progress counts sold loot, not direct kills"]);
            let now = now_secs();
            let missions = missions_today(now);
            let state = self.mission_state(uuid, now / 86_400);
            for (n, (menu_slot, mission)) in [19usize, 21, 23, 25, 31].iter().zip(missions.iter()).enumerate() {
                let title = mission_title(mission);
                let reward_line = format!("Reward: {}", money(mission.reward));
                let progress_line = if state.done[n] {
                    "Completed!".to_string()
                } else {
                    format!("Progress: {}", mission_progress_text(mission, state.progress[n]))
                };
                put(host, &mut items, *menu_slot, mission_icon(mission.kind), &title, &[&reward_line, &progress_line]);
            }
            let finished = state.done.iter().filter(|done| **done).count();
            let bonus_line = format!("Bonus: {}", money(MISSION_BONUS_CENTS));
            let status_line = if state.bonus_paid { "Completed!".to_string() } else { format!("Missions done: {}/{}", finished, MISSION_SLOTS) };
            put(host, &mut items, 40, "minecraft:nether_star", "All Missions Bonus", &[&bonus_line, &status_line]);
            put(host, &mut items, 13, "minecraft:gold_block", "VIP Missions", &["Three additional daily challenges", "Only permanent VIP members can progress", "Rewards are separate from normal missions"]);
            if self.has_vip(uuid) {
                let vip_missions = vip_missions_today(now);
                let vip_state = self.vip_missions.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).copied().unwrap_or_default();
                let vip_state = if vip_state.day == now / 86_400 { vip_state } else { VipMissionState { day: now / 86_400, ..VipMissionState::default() } };
                for (n, menu_slot) in [28usize, 30, 32].iter().enumerate() {
                    let mission = vip_missions[n];
                    let title = mission_title(&mission);
                    let reward_line = format!("VIP reward: {}", money(mission.reward));
                    let progress_line = if vip_state.done[n] { "Completed!".to_string() } else { format!("Progress: {}", mission_progress_text(&mission, vip_state.progress[n])) };
                    put(host, &mut items, *menu_slot, mission_icon(mission.kind), &title, &[&reward_line, &progress_line]);
                }
                let done_count = vip_state.done.iter().filter(|done| **done).count();
                let status = if vip_state.bonus_paid { "VIP daily bonus claimed".to_string() } else { format!("VIP missions: {}/3 complete", done_count) };
                put(host, &mut items, 34, "minecraft:nether_star", "VIP Mission Bonus", &["Complete all 3 VIP missions", "Extra reward: 500 coins", &status]);
            } else {
                put(host, &mut items, 30, "minecraft:barrier", "VIP Missions Locked", &["Buy the permanent VIP Pass to unlock", "Normal missions remain available"]);
            }
        }
        let mut sell_slots = HashMap::new();
        if page == Page::Sell {
            let table = price_table(&*host);
            let now = now_secs();
            let mut local: HashMap<usize, f64> = HashMap::new();
            let mut total_cents = 0u64;
            if let Some(player) = host.player(uuid) {
                if let Some(inventory) = player.inventory_slots(&*host) {
                    for (menu_slot, (inventory_slot, stack)) in inventory.into_iter().filter(|(slot, _)| *slot <= 35).enumerate().take(45) {
                        // Show the real inventory stack, with its price added as lore.
                        let count = u64::from(stack.count());
                        let lines: Vec<String> = match lookup(&table, stack.item()) {
                            Some((index, base)) => {
                                let price = boosted_base(index, base, now);
                                let recent = *local.entry(index).or_insert_with(|| self.recent_units(index, now));
                                let value = proceeds_cents(price, recent, count);
                                local.insert(index, recent + count as f64);
                                total_cents = total_cents.saturating_add(value);
                                let mut lines = vec![
                                    format!("Sells for {} each", money(unit_price_cents(price, recent))),
                                    format!("Stack value: {}", money(value)),
                                    format!("Shop XP: {} each ({} total)", item_shop_xp(index), item_shop_xp(index).saturating_mul(count)),
                                ];
                                if DYNAMIC_PRICING && recent >= 1.0 {
                                    lines.push(format!("Price modifier: {}%", modifier_percent(recent)));
                                }
                                if category_of(index) == featured_today(now) {
                                    lines.push(format!("Featured today: +{}%", FEATURED_BONUS_PERCENT));
                                }
                                lines.push("Click to sell this stack".to_string());
                                lines
                            }
                            None => vec!["Not sold in this shop".to_string()],
                        };
                        items[menu_slot] = Some(with_lore(stack, &lines));
                        sell_slots.insert(menu_slot, inventory_slot);
                    }
                }
            }
            // Keep the bottom row as navigation controls.
            put(host, &mut items, 49, "minecraft:arrow", "Back", &["Return to shop"]);
            let total_line = if total_cents == 0 {
                "No sellable items found".to_string()
            } else {
                format!("You will receive: {}", money(total_cents))
            };
            put(host, &mut items, 53, "minecraft:emerald_block", "Sell All", &["Sell all supported items", &total_line]);
            for (slot, category, icon) in [
                (46usize, 0usize, "minecraft:iron_pickaxe"),
                (47, 1, "minecraft:wheat"),
                (48, 2, "minecraft:bone"),
                (50, 3, "minecraft:oak_log"),
                (51, 4, "minecraft:cod"),
                (52, 5, "minecraft:saddle"),
            ] {
                let title = format!("Sell {}", CATEGORY_NAMES[category]);
                let note = if category == featured_today(now) {
                    format!("Featured today: +{}% sell price", FEATURED_BONUS_PERCENT)
                } else {
                    "Sell only this category's items".to_string()
                };
                put(host, &mut items, slot, icon, &title, &[&note]);
            }
        }
        let (pending_item, return_page) = self.sessions.lock().unwrap_or_else(|e| e.into_inner())
            .get(&uuid).map(|session| (session.pending_item, session.return_page)).unwrap_or((None, None));
        if page == Page::Quantity {
            if let Some((id, name)) = pending_item {
                let deal_note = if is_deal_today(id) { " (deal)" } else { "" };
                let price_line = format!("Price: {} each{}", money(current_buy_cents(id)), deal_note);
                let balance_line = format!("Your balance: {}", money(balance_cents));
                put(host, &mut items, 22, id, name, &[&price_line, &balance_line]);
                let favourite_title = if self.is_favourite(uuid, id) { "Remove from Favourites" } else { "Add to Favourites" };
                put(host, &mut items, 31, "minecraft:golden_apple", favourite_title, &["Quick access from the home page"]);
                let affordable = (balance_cents / current_buy_cents(id).max(1)).min(64);
                let max_line = format!("Buy {} (all you can afford, up to 64)", affordable);
                put(host, &mut items, 40, "minecraft:gold_ingot", "Buy Max", &[&max_line]);
            }
        }
        let Some(player) = host.player(uuid) else { return; };
        match player.open_chest_menu(host, 6, Text::literal(MENU_TITLE), items, MenuReplace::CloseFirst) {
            Ok(menu) => match menu.container_id(&*host) {
                Some(window) => {
                    self.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(uuid, Session { window, page, page_index, sell_slots, pending_item, return_page });
                }
                None => {
                    let _ = menu.close_container(host);
                }
            },
            Err(error) => eprintln!("[starling_economy_shop] open_chest_menu failed: {error:?}"),
        }
    }

    fn balance_cents(&self, uuid: u128) -> u64 {
        *self.balances.lock().unwrap_or_else(|e| e.into_inner()).entry(uuid).or_insert(START_BALANCE_CENTS)
    }

    fn has_vip(&self, uuid: u128) -> bool {
        self.vip.lock().unwrap_or_else(|e| e.into_inner()).contains(&uuid)
    }

    fn buy_vip(&self, host: &mut dyn ServerHost, uuid: u128) {
        if self.has_vip(uuid) {
            say(host, uuid, "[Shop] You already own the permanent VIP Pass.".to_string());
            self.open(host, uuid, Page::Vip);
            return;
        }
        let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
        let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
        if *balance < VIP_PASS_PRICE_CENTS {
            let have = *balance;
            drop(balances);
            say(host, uuid, format!("[Shop] VIP Pass costs {}. You have {}.", money(VIP_PASS_PRICE_CENTS), money(have)));
            return;
        }
        *balance -= VIP_PASS_PRICE_CENTS;
        let left = *balance;
        drop(balances);
        self.vip.lock().unwrap_or_else(|e| e.into_inner()).insert(uuid);
        self.log(uuid, format!("Purchased permanent VIP Pass for {}", money(VIP_PASS_PRICE_CENTS)));
        self.save_all(&*host);
        say(host, uuid, format!("[Shop] VIP Pass activated permanently! Remaining balance: {}.", money(left)));
        self.open(host, uuid, Page::Vip);
    }

    fn buy_quantity(&self, host: &mut dyn ServerHost, uuid: u128, item_id: &str, display: &str, quantity: u64) {
        let mut quantity = quantity;
        if let Some(limit) = limit_for(item_id) {
            let already = self.purchased.lock().unwrap_or_else(|e| e.into_inner())
                .get(&(uuid, item_id.to_string())).copied().unwrap_or(0);
            let remaining = limit.saturating_sub(already);
            if remaining == 0 {
                say(host, uuid, format!("[Shop] Limit reached: you can't buy more {} until the server restarts.", display));
                return;
            }
            quantity = quantity.min(remaining);
        }
        let base_price_cents = current_buy_cents(item_id);
        // VIP discount is applied at checkout; market/deal pricing is calculated first.
        let price_cents = if self.has_vip(uuid) {
            base_price_cents.saturating_mul(100 - VIP_BUY_DISCOUNT_PERCENT) / 100
        } else { base_price_cents };
        let total = price_cents.saturating_mul(quantity);
        let have = self.balance_cents(uuid);
        if have < total {
            say(host, uuid, format!("Not enough money: {} x{} costs {}, you have {}.", display, quantity, money(total), money(have)));
            return;
        }
        let Some(player) = host.player(uuid) else { return; };
        let Some(stack) = plain_item(host, item_id) else { return; };
        let mut bought = 0u64;
        // Insert one item at a time; charge only for items accepted by the inventory.
        for _ in 0..quantity {
            if player.give_stack(host, stack.clone()).is_ok() { bought += 1; } else { break; }
        }
        if bought > 0 {
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
            *balance = balance.saturating_sub(price_cents.saturating_mul(bought));
            let left = *balance;
            drop(balances);
            if limit_for(item_id).is_some() {
                *self.purchased.lock().unwrap_or_else(|e| e.into_inner()).entry((uuid, item_id.to_string())).or_insert(0) += bought;
            }
            say(host, uuid, format!("[Shop] You bought {}x {} for {}. Balance: {}.", bought, display, money(price_cents.saturating_mul(bought)), money(left)));
            self.log(uuid, format!("Bought {}x {} for {}", bought, display, money(price_cents.saturating_mul(bought))));
            self.note_purchase(uuid, bought, price_cents.saturating_mul(bought));
            let actual_spend = price_cents.saturating_mul(bought);
            if let Some(item_index) = CATALOG.iter().position(|entry| entry.0 == item_id) {
                self.add_item_shop_xp(uuid, item_index, bought);
            }
            self.mission_event(host, uuid, Activity::Bought { deal: is_deal_today(item_id), units: bought, cents: actual_spend });
            self.save_all(&*host);
        }
        let return_to = self.sessions.lock().unwrap_or_else(|e| e.into_inner())
            .get(&uuid).and_then(|session| session.return_page);
        if let Some((page, page_index)) = return_to { self.open_page(host, uuid, page, page_index); }
    }

    fn buy_target(&self, uuid: u128, page: Page, page_index: usize, slot: usize) -> Option<(&'static str, &'static str)> {
        if page == Page::Buy {
            return match slot {
                10 => Some(("minecraft:diamond", "Diamond")),
                12 => Some(("minecraft:iron_ingot", "Iron Ingot")),
                14 => Some(("minecraft:gold_ingot", "Gold Ingot")),
                16 => Some(("minecraft:bread", "Bread")),
                _ => None,
            };
        }
        let entries = self.entries_of(page, uuid);
        let slots: Vec<usize> = if page == Page::Deals {
            vec![20, 22, 24]
        } else {
            (10usize..44).filter(|s| s % 9 != 0 && s % 9 != 8).collect()
        };
        let index = slots.iter().position(|s| *s == slot)?;
        entries.get(page_index.saturating_mul(slots.len()) + index).copied()
    }

    /// Reads the saved wallets, stats and history once, before anything changes them.
    fn ensure_loaded(&self, host: &dyn ServerHost) {
        if *self.loaded.lock().unwrap_or_else(|e| e.into_inner()) { return; }
        let wallets = read_data(host, WALLET_FILE);
        let stats = read_data(host, STATS_FILE);
        let history = read_data(host, HISTORY_FILE);
        let daily = read_data(host, DAILY_FILE);
        let favourites = read_data(host, FAVOURITES_FILE);
        let pstats = read_data(host, PLAYERSTATS_FILE);
        let contracts = read_data(host, CONTRACTS_FILE);
        let missions = read_data(host, MISSIONS_FILE);
        let vip_missions = read_data(host, VIP_MISSIONS_FILE);
        let vip = read_data(host, VIP_FILE);
        let shop_xp = read_data(host, XP_FILE);
        // If a file exists but cannot be read, try again later instead of overwriting it.
        if matches!(wallets, DataFile::Unavailable) || matches!(stats, DataFile::Unavailable) || matches!(history, DataFile::Unavailable)
            || matches!(daily, DataFile::Unavailable) || matches!(favourites, DataFile::Unavailable)
            || matches!(pstats, DataFile::Unavailable) || matches!(contracts, DataFile::Unavailable)
            || matches!(missions, DataFile::Unavailable) || matches!(vip_missions, DataFile::Unavailable) || matches!(vip, DataFile::Unavailable) || matches!(shop_xp, DataFile::Unavailable) {
            return;
        }
        if let DataFile::Text(text) = wallets {
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let (Some(id), Some(cents)) = (parts.next(), parts.next()) else { continue; };
                let (Ok(uuid), Ok(cents)) = (u128::from_str_radix(id, 16), cents.parse::<u64>()) else { continue; };
                balances.insert(uuid, cents);
            }
        }
        if let DataFile::Text(text) = stats {
            let mut table = self.stats.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let (Some(index), Some(units), Some(cents)) = (parts.next(), parts.next(), parts.next()) else { continue; };
                let (Ok(index), Ok(units), Ok(cents)) = (index.parse::<usize>(), units.parse::<u64>(), cents.parse::<u64>()) else { continue; };
                if index < CATALOG.len() {
                    table.insert(index, (units, cents));
                }
            }
        }
        if let DataFile::Text(text) = history {
            let mut table = self.history.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let Some((id, entry)) = line.split_once(' ') else { continue; };
                let Ok(uuid) = u128::from_str_radix(id, 16) else { continue; };
                table.entry(uuid).or_default().push(entry.to_string());
            }
        }
        if let DataFile::Text(text) = daily {
            let mut table = self.daily.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let (Some(id), Some(last), Some(streak)) = (parts.next(), parts.next(), parts.next()) else { continue; };
                let (Ok(uuid), Ok(last), Ok(streak)) = (u128::from_str_radix(id, 16), last.parse::<u64>(), streak.parse::<u32>()) else { continue; };
                table.insert(uuid, (last, streak));
            }
        }
        if let DataFile::Text(text) = favourites {
            let mut table = self.favourites.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let Some((id, list)) = line.split_once(' ') else { continue; };
                let Ok(uuid) = u128::from_str_radix(id, 16) else { continue; };
                let ids: Vec<String> = list.split(',').filter(|saved| !saved.is_empty()).map(|saved| saved.to_string()).collect();
                table.insert(uuid, ids);
            }
        }
        if let DataFile::Text(text) = pstats {
            let mut table = self.pstats.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let numbers: Vec<&str> = line.split_whitespace().collect();
                if numbers.len() != 7 { continue; }
                let Ok(uuid) = u128::from_str_radix(numbers[0], 16) else { continue; };
                let values: Vec<u64> = numbers[1..].iter().filter_map(|number| number.parse::<u64>().ok()).collect();
                if values.len() != 6 { continue; }
                table.insert(uuid, PlayerStats {
                    sold_cents: values[0],
                    spent_cents: values[1],
                    sold_units: values[2],
                    bought_units: values[3],
                    rewards_cents: values[4],
                    best_sale_cents: values[5],
                });
            }
        }
        if let DataFile::Text(text) = contracts {
            let mut table = self.contracts.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let (Some(id), Some(day), Some(units), Some(paid)) = (parts.next(), parts.next(), parts.next(), parts.next()) else { continue; };
                let (Ok(uuid), Ok(day), Ok(units)) = (u128::from_str_radix(id, 16), day.parse::<u64>(), units.parse::<u64>()) else { continue; };
                table.insert(uuid, (day, units, paid == "1"));
            }
        }
        if let DataFile::Text(text) = shop_xp {
            let mut table = self.shop_xp.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let mut parts = line.split_whitespace();
                let (Some(id), Some(pending), Some(claimed)) = (parts.next(), parts.next(), parts.next()) else { continue; };
                let (Ok(uuid), Ok(pending), Ok(claimed)) = (u128::from_str_radix(id, 16), pending.parse::<u64>(), claimed.parse::<u64>()) else { continue; };
                table.insert(uuid, (pending, claimed));
            }
        }
        if let DataFile::Text(text) = vip_missions {
            let mut table = self.vip_missions.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() != 6 { continue; }
                let (Ok(uuid), Ok(day), Ok(p0), Ok(p1), Ok(p2), Ok(flags)) = (
                    u128::from_str_radix(parts[0], 16), parts[1].parse::<u64>(), parts[2].parse::<u64>(),
                    parts[3].parse::<u64>(), parts[4].parse::<u64>(), parts[5].parse::<u8>(),
                ) else { continue; };
                table.insert(uuid, VipMissionState { day, progress: [p0, p1, p2],
                    done: [flags & 1 != 0, flags & 2 != 0, flags & 4 != 0], bonus_paid: flags & 8 != 0 });
            }
        }
        if let DataFile::Text(text) = vip {
            let mut table = self.vip.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                if let Ok(uuid) = u128::from_str_radix(line.trim(), 16) { table.insert(uuid); }
            }
        }
        if let DataFile::Text(text) = missions {
            let mut table = self.missions.lock().unwrap_or_else(|e| e.into_inner());
            for line in text.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() != 7 && parts.len() != 9 { continue; }
                let Ok(uuid) = u128::from_str_radix(parts[0], 16) else { continue; };
                if parts.len() == 7 {
                    // Backward compatibility with the 3-mission 2.1.0 save format.
                    let (Ok(day), Ok(p0), Ok(p1), Ok(p2), Ok(flags), Ok(mask)) = (
                        parts[1].parse::<u64>(), parts[2].parse::<u64>(), parts[3].parse::<u64>(), parts[4].parse::<u64>(),
                        parts[5].parse::<u8>(), u128::from_str_radix(parts[6], 16),
                    ) else { continue; };
                    table.insert(uuid, MissionState {
                        day, progress: [p0, p1, p2, 0, 0],
                        done: [flags & 1 != 0, flags & 2 != 0, flags & 4 != 0, false, false],
                        bonus_paid: flags & 8 != 0, variety_mask: mask,
                    });
                } else if parts.len() == 9 {
                    let (Ok(day), Ok(p0), Ok(p1), Ok(p2), Ok(p3), Ok(p4), Ok(flags), Ok(mask)) = (
                        parts[1].parse::<u64>(), parts[2].parse::<u64>(), parts[3].parse::<u64>(), parts[4].parse::<u64>(),
                        parts[5].parse::<u64>(), parts[6].parse::<u64>(), parts[7].parse::<u8>(), u128::from_str_radix(parts[8], 16),
                    ) else { continue; };
                    table.insert(uuid, MissionState {
                        day, progress: [p0, p1, p2, p3, p4],
                        done: [flags & 1 != 0, flags & 2 != 0, flags & 4 != 0, flags & 8 != 0, flags & 16 != 0],
                        bonus_paid: flags & 32 != 0, variety_mask: mask,
                    });
                }
            }
        }
        *self.loaded.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }

    /// Writes wallets, stats and history to the world's mod data folder.
    fn save_all(&self, host: &dyn ServerHost) {
        if !*self.loaded.lock().unwrap_or_else(|e| e.into_inner()) { return; }
        let mut wallets = String::new();
        {
            let balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let mut rows: Vec<(u128, u64)> = balances.iter().map(|(uuid, cents)| (*uuid, *cents)).collect();
            rows.sort();
            for (uuid, cents) in rows {
                wallets.push_str(&format!("{:x} {}\n", uuid, cents));
            }
        }
        let mut stats = String::new();
        {
            let table = self.stats.lock().unwrap_or_else(|e| e.into_inner());
            let mut rows: Vec<(usize, u64, u64)> = table.iter().map(|(index, value)| (*index, value.0, value.1)).collect();
            rows.sort();
            for (index, units, cents) in rows {
                stats.push_str(&format!("{} {} {}\n", index, units, cents));
            }
        }
        let mut history = String::new();
        {
            let table = self.history.lock().unwrap_or_else(|e| e.into_inner());
            let mut players: Vec<&u128> = table.keys().collect();
            players.sort();
            for uuid in players {
                for entry in &table[uuid] {
                    history.push_str(&format!("{:x} {}\n", uuid, entry));
                }
            }
        }
        let mut daily = String::new();
        {
            let table = self.daily.lock().unwrap_or_else(|e| e.into_inner());
            let mut rows: Vec<(u128, u64, u32)> = table.iter().map(|(uuid, value)| (*uuid, value.0, value.1)).collect();
            rows.sort();
            for (uuid, last, streak) in rows {
                daily.push_str(&format!("{:x} {} {}\n", uuid, last, streak));
            }
        }
        let mut favourites = String::new();
        {
            let table = self.favourites.lock().unwrap_or_else(|e| e.into_inner());
            let mut players: Vec<&u128> = table.keys().collect();
            players.sort();
            for uuid in players {
                favourites.push_str(&format!("{:x} {}\n", uuid, table[uuid].join(",")));
            }
        }
        let mut pstats = String::new();
        {
            let table = self.pstats.lock().unwrap_or_else(|e| e.into_inner());
            let mut players: Vec<&u128> = table.keys().collect();
            players.sort();
            for uuid in players {
                let entry = table[uuid];
                pstats.push_str(&format!(
                    "{:x} {} {} {} {} {} {}\n",
                    uuid, entry.sold_cents, entry.spent_cents, entry.sold_units, entry.bought_units, entry.rewards_cents, entry.best_sale_cents
                ));
            }
        }
        let mut contracts = String::new();
        {
            let table = self.contracts.lock().unwrap_or_else(|e| e.into_inner());
            let mut rows: Vec<(u128, u64, u64, bool)> = table.iter().map(|(uuid, value)| (*uuid, value.0, value.1, value.2)).collect();
            rows.sort();
            for (uuid, day, units, paid) in rows {
                contracts.push_str(&format!("{:x} {} {} {}\n", uuid, day, units, if paid { 1 } else { 0 }));
            }
        }
        let mut vip = String::new();
        {
            let table = self.vip.lock().unwrap_or_else(|e| e.into_inner());
            let mut players: Vec<u128> = table.iter().copied().collect();
            players.sort();
            for uuid in players { vip.push_str(&format!("{:x}\n", uuid)); }
        }
        let mut missions = String::new();
        {
            let table = self.missions.lock().unwrap_or_else(|e| e.into_inner());
            let mut players: Vec<&u128> = table.keys().collect();
            players.sort();
            for uuid in players {
                let entry = table[uuid];
                let flags = (entry.done[0] as u8) | ((entry.done[1] as u8) << 1) | ((entry.done[2] as u8) << 2)
                    | ((entry.done[3] as u8) << 3) | ((entry.done[4] as u8) << 4) | ((entry.bonus_paid as u8) << 5);
                // Named format arguments make the persisted field count explicit.
                // This avoids the positional-argument mismatch reported by the compiler.
                missions.push_str(&format!(
                    "{player_uuid:x} {day} {p0} {p1} {p2} {p3} {p4} {flags} {variety_mask:x}\n",
                    player_uuid = uuid,
                    day = entry.day,
                    p0 = entry.progress[0],
                    p1 = entry.progress[1],
                    p2 = entry.progress[2],
                    p3 = entry.progress[3],
                    p4 = entry.progress[4],
                    flags = flags,
                    variety_mask = entry.variety_mask,
                ));
            }
        }
        let mut vip_missions = String::new();
        {
            let table = self.vip_missions.lock().unwrap_or_else(|e| e.into_inner());
            let mut players: Vec<u128> = table.keys().copied().collect();
            players.sort();
            for uuid in players {
                let entry = table[&uuid];
                let flags = (entry.done[0] as u8) | ((entry.done[1] as u8) << 1) | ((entry.done[2] as u8) << 2) | ((entry.bonus_paid as u8) << 3);
                vip_missions.push_str(&format!("{:x} {} {} {} {} {}\n", uuid, entry.day, entry.progress[0], entry.progress[1], entry.progress[2], flags));
            }
        }
        let mut xp = String::new();
        {
            let table = self.shop_xp.lock().unwrap_or_else(|e| e.into_inner());
            let mut rows: Vec<(u128, u64, u64)> = table.iter().map(|(uuid, value)| (*uuid, value.0, value.1)).collect();
            rows.sort();
            for (uuid, pending, claimed) in rows { xp.push_str(&format!("{:x} {} {}\n", uuid, pending, claimed)); }
        }
        let ok = write_data(host, WALLET_FILE, &wallets)
            & write_data(host, STATS_FILE, &stats)
            & write_data(host, HISTORY_FILE, &history)
            & write_data(host, DAILY_FILE, &daily)
            & write_data(host, FAVOURITES_FILE, &favourites)
            & write_data(host, PLAYERSTATS_FILE, &pstats)
            & write_data(host, CONTRACTS_FILE, &contracts)
            & write_data(host, MISSIONS_FILE, &missions)
            & write_data(host, VIP_MISSIONS_FILE, &vip_missions)
            & write_data(host, VIP_FILE, &vip)
            & write_data(host, XP_FILE, &xp);
        if !ok {
            eprintln!("[starling_economy_shop] could not save the shop data");
        }
    }

    // Shop XP is based on the individual item, not transaction value. Every catalogue
    // entry receives a unique fixed XP value: cheaper/common items rank lower, while
    // higher-priced/rarer items rank higher. XP is pending until the player claims it.
    fn add_item_shop_xp(&self, uuid: u128, item_index: usize, units: u64) {
        if units == 0 { return; }
        let earned = item_shop_xp(item_index).saturating_mul(units);
        let mut table = self.shop_xp.lock().unwrap_or_else(|e| e.into_inner());
        let entry = table.entry(uuid).or_insert((0, 0));
        entry.0 = entry.0.saturating_add(earned);
    }

    fn shop_xp_of(&self, uuid: u128) -> (u64, u64) {
        self.shop_xp.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).copied().unwrap_or((0, 0))
    }

    fn claim_shop_xp(&self, host: &mut dyn ServerHost, uuid: u128) {
        let mut table = self.shop_xp.lock().unwrap_or_else(|e| e.into_inner());
        let entry = table.entry(uuid).or_insert((0, 0));
        if entry.0 == 0 {
            say(host, uuid, format!("[Shop XP] No XP waiting to claim. Total claimed: {} XP.", entry.1));
            return;
        }
        let amount = entry.0;
        entry.0 = 0;
        entry.1 = entry.1.saturating_add(amount);
        let total = entry.1;
        drop(table);
        self.save_all(&*host);
        say(host, uuid, format!("[Shop XP] Claimed {} XP! Total claimed: {} XP. These are Economy Shop XP points.", amount, total));
        self.open(host, uuid, Page::Home);
    }

    fn log(&self, uuid: u128, line: String) {
        let mut table = self.history.lock().unwrap_or_else(|e| e.into_inner());
        let list = table.entry(uuid).or_default();
        list.push(line);
        if list.len() > HISTORY_LIMIT {
            let extra = list.len() - HISTORY_LIMIT;
            list.drain(0..extra);
        }
    }

    /// The player's transactions, newest first.
    fn history_of(&self, uuid: u128) -> Vec<String> {
        let table = self.history.lock().unwrap_or_else(|e| e.into_inner());
        table.get(&uuid).map(|list| list.iter().rev().cloned().collect()).unwrap_or_default()
    }

    /// Items shown on a page that picks items: a category, the favourites or today's deals.
    fn entries_of(&self, page: Page, uuid: u128) -> Vec<(&'static str, &'static str)> {
        match page {
            Page::Favourites => {
                let ids = self.favourites.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).cloned().unwrap_or_default();
                ids.iter().filter_map(|id| find_entry(id)).collect()
            }
            Page::Deals => deal_ids(now_secs()).into_iter().filter_map(find_entry).collect(),
            _ => category_entries(page).0,
        }
    }

    /// Units of an item sold lately, faded by the time since they were sold.
    fn recent_units(&self, index: usize, now: u64) -> f64 {
        if !DYNAMIC_PRICING { return 0.0; }
        let table = self.recent.lock().unwrap_or_else(|e| e.into_inner());
        match table.get(&index) {
            Some((units, stamp)) => {
                let age = now.saturating_sub(*stamp) as f64;
                units * 0.5f64.powf(age / RECOVERY_HALF_LIFE_SECS)
            }
            None => 0.0,
        }
    }

    fn add_recent(&self, index: usize, units: u64, now: u64) {
        if !DYNAMIC_PRICING { return; }
        let current = self.recent_units(index, now);
        self.recent.lock().unwrap_or_else(|e| e.into_inner()).insert(index, (current + units as f64, now));
    }

    fn is_favourite(&self, uuid: u128, id: &str) -> bool {
        self.favourites.lock().unwrap_or_else(|e| e.into_inner())
            .get(&uuid).map(|list| list.iter().any(|saved| saved.as_str() == id)).unwrap_or(false)
    }

    /// Adds or removes a favourite. Returns true if the item is a favourite afterwards.
    fn toggle_favourite(&self, uuid: u128, id: &str) -> bool {
        let mut table = self.favourites.lock().unwrap_or_else(|e| e.into_inner());
        let list = table.entry(uuid).or_default();
        if let Some(position) = list.iter().position(|saved| saved.as_str() == id) {
            list.remove(position);
            false
        } else if list.len() < FAVOURITES_LIMIT {
            list.push(id.to_string());
            true
        } else {
            false
        }
    }

    fn claim_daily(&self, host: &mut dyn ServerHost, uuid: u128, reopen: bool) {
        let now = now_secs();
        let (last, streak) = self.daily.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).copied().unwrap_or((0, 0));
        let ready_at = last.saturating_add(DAILY_COOLDOWN_SECS);
        if last != 0 && now < ready_at {
            let left = ready_at.saturating_sub(now);
            say(host, uuid, format!("[Shop] Daily reward ready in {}h {}m.", left / 3600, (left % 3600) / 60));
        } else {
            let kept = last != 0 && now <= last.saturating_add(DAILY_STREAK_WINDOW_SECS);
            let new_streak = if kept { (streak + 1).min(DAILY_MAX_STREAK) } else { 1 };
            let base_reward = DAILY_BASE_CENTS.saturating_add(DAILY_STREAK_BONUS_CENTS.saturating_mul(u64::from(new_streak - 1)));
            let reward = if self.has_vip(uuid) { base_reward.saturating_mul(100 + VIP_DAILY_BONUS_PERCENT) / 100 } else { base_reward };
            self.daily.lock().unwrap_or_else(|e| e.into_inner()).insert(uuid, (now, new_streak));
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
            *balance = balance.saturating_add(reward);
            let total = *balance;
            drop(balances);
            say(host, uuid, format!("[Shop] Daily reward: {} (streak {}). Balance: {}.", money(reward), new_streak, money(total)));
            self.log(uuid, format!("Daily reward {} (streak {})", money(reward), new_streak));
            self.note_reward(uuid, reward);
            self.mission_event(host, uuid, Activity::Claimed);
            self.save_all(&*host);
        }
        if reopen {
            self.open(host, uuid, Page::Home);
        }
    }

    fn stats_of(&self, uuid: u128) -> PlayerStats {
        self.pstats.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).copied().unwrap_or_default()
    }

    fn note_sale(&self, uuid: u128, units: u64, cents: u64) {
        let mut table = self.pstats.lock().unwrap_or_else(|e| e.into_inner());
        let entry = table.entry(uuid).or_default();
        entry.sold_cents = entry.sold_cents.saturating_add(cents);
        entry.sold_units = entry.sold_units.saturating_add(units);
        entry.best_sale_cents = entry.best_sale_cents.max(cents);
    }

    fn note_purchase(&self, uuid: u128, units: u64, cents: u64) {
        let mut table = self.pstats.lock().unwrap_or_else(|e| e.into_inner());
        let entry = table.entry(uuid).or_default();
        entry.spent_cents = entry.spent_cents.saturating_add(cents);
        entry.bought_units = entry.bought_units.saturating_add(units);
    }

    fn note_reward(&self, uuid: u128, cents: u64) {
        let mut table = self.pstats.lock().unwrap_or_else(|e| e.into_inner());
        let entry = table.entry(uuid).or_default();
        entry.rewards_cents = entry.rewards_cents.saturating_add(cents);
    }

    /// Icon and text lines for the Daily Contract button.
    fn contract_lines(&self, uuid: u128) -> (&'static str, Vec<String>) {
        let now = now_secs();
        let Some((index, target, reward)) = contract_today(now) else {
            return ("minecraft:writable_book", vec!["No contract today".to_string()]);
        };
        let (day, units, paid) = self.contracts.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).copied().unwrap_or((0, 0, false));
        let (units, paid) = if day == now / 86_400 { (units, paid) } else { (0, false) };
        let mut lines = vec![
            format!("Sell {}x {}", target, pretty(CATALOG[index].0)),
            format!("Bonus: {}", money(reward)),
        ];
        lines.push(if paid { "Completed today!".to_string() } else { format!("Progress: {}/{}", units.min(target), target) });
        (CATALOG[index].0, lines)
    }

    fn contract_status(&self, host: &mut dyn ServerHost, uuid: u128) {
        let (_, lines) = self.contract_lines(uuid);
        for line in lines {
            say(host, uuid, format!("[Shop] Daily contract: {}", line));
        }
    }

    /// Counts units sold toward today's contract and pays the bonus once it is complete.
    fn contract_progress(&self, host: &mut dyn ServerHost, uuid: u128, index: usize, units: u64) {
        let now = now_secs();
        let Some((target_index, target, reward)) = contract_today(now) else { return; };
        if index != target_index { return; }
        let day = now / 86_400;
        let mut completed = false;
        {
            let mut table = self.contracts.lock().unwrap_or_else(|e| e.into_inner());
            let entry = table.entry(uuid).or_insert((day, 0, false));
            if entry.0 != day {
                *entry = (day, 0, false);
            }
            if !entry.2 {
                entry.1 = entry.1.saturating_add(units);
                if entry.1 >= target {
                    entry.2 = true;
                    completed = true;
                }
            }
        }
        if completed {
            let paid_reward = if self.has_vip(uuid) {
                reward.saturating_mul(100 + VIP_CONTRACT_BONUS_PERCENT) / 100
            } else { reward };
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
            *balance = balance.saturating_add(paid_reward);
            let total = *balance;
            drop(balances);
            self.note_reward(uuid, paid_reward);
            say(host, uuid, format!("[Shop] Contract complete! Bonus {}. Balance: {}.", money(paid_reward), money(total)));
            self.log(uuid, format!("Contract bonus {}", money(paid_reward)));
        }
        self.save_all(&*host);
    }

    fn welcome(&self, host: &mut dyn ServerHost, uuid: u128) {
        self.ensure_loaded(&*host);
        let now = now_secs();
        // The API 0.2 login hook exposes the joining player's UUID, but this project
        // does not have a verified server-wide player enumeration/broadcast API.
        // Therefore the full join card is sent privately to the joining player.
        say(host, uuid, format!("[{}] Welcome to the world!", WELCOME_BRAND));
        say(host, uuid, "[Shop] Your player profile:".to_string());
        say(host, uuid, format!("[Shop] Wallet balance: {}", money(self.balance_cents(uuid))));
        say(host, uuid, format!("[Shop] VIP status: {}", if self.has_vip(uuid) { "ACTIVE (permanent)" } else { "Not owned" }));
        say(host, uuid, "[Shop] Commands: /shop, /shophelp, /money".to_string());
        let last = self.daily.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).map(|entry| entry.0).unwrap_or(0);
        if last == 0 || now >= last.saturating_add(DAILY_COOLDOWN_SECS) {
            say(host, uuid, "[Shop] Daily reward: READY — use /daily".to_string());
        } else {
            let remaining = last.saturating_add(DAILY_COOLDOWN_SECS).saturating_sub(now);
            say(host, uuid, format!("[Shop] Daily reward: cooldown ({}h {}m remaining)", remaining / 3600, (remaining % 3600) / 60));
        }
        say(host, uuid, format!("[Shop] Market special: {} items sell for +{}% today.", CATEGORY_NAMES[featured_today(now)], FEATURED_BONUS_PERCENT));
        say(host, uuid, "[Shop] Daily missions: check your progress with /missions".to_string());
        say(host, uuid, "[Shop] Daily contract information:".to_string());
        self.contract_status(host, uuid);
        say(host, uuid, "[Shop] Market trends: open /shop and visit Market Trends for the top price increases and drops.".to_string());
    }

    /// The player's mission progress for the given UTC day (empty if their saved progress is from another day).
    fn mission_state(&self, uuid: u128, day: u64) -> MissionState {
        let state = self.missions.lock().unwrap_or_else(|e| e.into_inner()).get(&uuid).copied().unwrap_or_default();
        if state.day == day { state } else { MissionState { day, ..MissionState::default() } }
    }

    /// Counts what the player just did toward today's missions and pays any that finish.
    fn mission_event(&self, host: &mut dyn ServerHost, uuid: u128, activity: Activity) {
        let now = now_secs();
        let day = now / 86_400;
        let missions = missions_today(now);
        let (finished, bonus, changed) = {
            let mut table = self.missions.lock().unwrap_or_else(|e| e.into_inner());
            let state = table.entry(uuid).or_default();
            if state.day != day {
                *state = MissionState { day, ..MissionState::default() };
            }
            apply_activity(state, &missions, activity)
        };
        let mut reward = 0u64;
        for slot in &finished {
            reward = reward.saturating_add(missions[*slot].reward);
            say(host, uuid, format!("[Shop] Mission complete: {}! +{}", mission_title(&missions[*slot]), money(missions[*slot].reward)));
        }
        if bonus {
            reward = reward.saturating_add(MISSION_BONUS_CENTS);
            say(host, uuid, format!("[Shop] All missions complete! Bonus +{}", money(MISSION_BONUS_CENTS)));
        }
        if reward > 0 {
            if self.has_vip(uuid) {
                reward = reward.saturating_mul(100 + VIP_MISSION_BONUS_PERCENT) / 100;
            }
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
            *balance = balance.saturating_add(reward);
            let total = *balance;
            drop(balances);
            self.note_reward(uuid, reward);
            self.log(uuid, format!("Missions paid {}", money(reward)));
            say(host, uuid, format!("[Shop] Balance: {}.", money(total)));
        }
        let mut vip_changed = false;
        if self.has_vip(uuid) {
            let vip_list = vip_missions_today(now);
            let (vip_finished, vip_bonus) = {
                let mut table = self.vip_missions.lock().unwrap_or_else(|e| e.into_inner());
                let state = table.entry(uuid).or_default();
                if state.day != day { *state = VipMissionState { day, ..VipMissionState::default() }; }
                let mut finished = Vec::new();
                for (slot, mission) in vip_list.iter().enumerate() {
                    if state.done[slot] { continue; }
                    let before = state.progress[slot];
                    let after = match (mission.kind, activity) {
                        (MissionKind::SellUnits, Activity::Sold { units, .. }) => before.saturating_add(units),
                        (MissionKind::NetherMonsterDrops, Activity::Sold { index, units, .. }) if is_nether_monster_drop(index) => before.saturating_add(units),
                        (MissionKind::RareMonsterDrops, Activity::Sold { index, units, .. }) if is_rare_monster_drop(index) => before.saturating_add(units),
                        _ => before,
                    };
                    if after != before { state.progress[slot] = after; vip_changed = true; }
                    if after >= mission.target { state.done[slot] = true; finished.push(slot); vip_changed = true; }
                }
                let bonus = !state.bonus_paid && state.done.iter().all(|done| *done);
                if bonus { state.bonus_paid = true; vip_changed = true; }
                (finished, bonus)
            };
            let mut vip_reward = 0u64;
            for slot in vip_finished {
                vip_reward = vip_reward.saturating_add(vip_list[slot].reward);
                say(host, uuid, format!("[Shop] VIP mission complete: {}! +{}", mission_title(&vip_list[slot]), money(vip_list[slot].reward)));
            }
            if vip_bonus {
                vip_reward = vip_reward.saturating_add(coins(500));
                say(host, uuid, "[Shop] All VIP missions completed! +500 coins bonus.".to_string());
            }
            if vip_reward > 0 {
                let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
                let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
                *balance = balance.saturating_add(vip_reward);
                let total = *balance;
                drop(balances);
                self.note_reward(uuid, vip_reward);
                self.log(uuid, format!("VIP mission rewards {}", money(vip_reward)));
                say(host, uuid, format!("[Shop] VIP mission rewards paid. Balance: {}.", money(total)));
            }
        }
        if changed || bonus || vip_changed {
            self.save_all(&*host);
        }
    }

    fn record_sale(&self, index: usize, units: u64, cents: u64) {
        let mut stats = self.stats.lock().unwrap_or_else(|e| e.into_inner());
        let entry = stats.entry(index).or_insert((0, 0));
        entry.0 = entry.0.saturating_add(units);
        entry.1 = entry.1.saturating_add(cents);
    }

    /// Best ten items by money paid out: (catalogue index, units sold, cents paid).
    fn top_sellers(&self) -> Vec<(usize, u64, u64)> {
        let stats = self.stats.lock().unwrap_or_else(|e| e.into_inner());
        let mut list: Vec<(usize, u64, u64)> = stats.iter().map(|(index, value)| (*index, value.0, value.1)).collect();
        list.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
        list.truncate(10);
        list
    }

    fn sell_all(&self, host: &mut dyn ServerHost, uuid: u128, reopen: Option<Page>, only: Option<usize>) {
        let Some(player) = host.player(uuid) else { return; };
        let Some(inventory) = player.inventory_slots(&*host) else { return; };
        let table = price_table(&*host);
        let now = now_secs();
        let mut earned = 0u64;
        let mut sales: Vec<(usize, u64, u64)> = Vec::new();
        for (slot, stack) in inventory {
            if slot <= 35 {
                if let Some((index, price)) = lookup(&table, stack.item()) {
                    if let Some(category) = only {
                        if category_of(index) != category { continue; }
                    }
                    let price = boosted_base(index, price, now);
                    let units = u64::from(stack.count());
                    let base_credit = proceeds_cents(price, self.recent_units(index, now), units);
                    let credit = if self.has_vip(uuid) { base_credit.saturating_mul(100 + VIP_SELL_BONUS_PERCENT) / 100 } else { base_credit };
                    if player.set_inventory_slot(host, slot, None).is_ok() {
                        self.add_recent(index, units, now);
                        earned = earned.saturating_add(credit);
                        sales.push((index, units, credit));
                    }
                }
            }
        }
        let stacks = sales.len();
        let contract_hits: Vec<(usize, u64)> = sales.iter().map(|sale| (sale.0, sale.1)).collect();
        let mission_sales = sales.clone();
        for (index, units, credit) in sales {
            self.add_item_shop_xp(uuid, index, units);
            self.record_sale(index, units, credit);
            self.note_sale(uuid, units, credit);
        }
        if earned > 0 {
            let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
            let balance = balances.entry(uuid).or_insert(START_BALANCE_CENTS);
            *balance = balance.saturating_add(earned);
            let left = *balance;
            drop(balances);
            say(host, uuid, format!("{} Balance: {}.", msg(MSG_SELL_SUCCESS, earned), money(left)));
            self.log(uuid, format!("Sold {} stacks for {}", stacks, money(earned)));
            self.save_all(&*host);
            for (index, units) in contract_hits {
                self.contract_progress(host, uuid, index, units);
            }
            for sale in mission_sales {
                self.mission_event(host, uuid, Activity::Sold { index: sale.0, units: sale.1, cents: sale.2 });
            }
            self.mission_event(host, uuid, Activity::UsedSellAll);
        } else {
            say(host, uuid, MSG_INVALID_ITEMS.to_string());
        }
        if let Some(next) = reopen {
            self.open(host, uuid, next);
        }
    }

    fn clicked(&self, host: &mut dyn ServerHost, event: &MenuClickedEvent) {
        let (page, page_index, sell_inventory_slot) = {
            let sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
            let Some(session) = sessions.get(&event.uuid) else { return; };
            if session.window != event.window { return; }
            (session.page, session.page_index, session.sell_slots.get(&(event.slot.max(0) as usize)).copied())
        };
        if event.slot < 0 { return; }
        self.ensure_loaded(&*host);
        let slot = event.slot as usize;
        if page == Page::Vip && slot == 22 {
            self.buy_vip(host, event.uuid);
            return;
        }
        if page == Page::Vip && slot == 49 {
            self.open(host, event.uuid, Page::Home);
            return;
        }
        if page == Page::Home && slot == 24 {
            self.claim_shop_xp(host, event.uuid);
            return;
        }
        if page == Page::Home && slot == 44 {
            self.open(host, event.uuid, Page::Vip);
            return;
        }
        // EZShop-style Sell All button. Unsupported inventory items remain untouched.
        if page == Page::Sell && slot == 53 {
            self.sell_all(host, event.uuid, Some(Page::Sell), None);
            return;
        }
        // Quick Sell button on the home page.
        if page == Page::Home && slot == 13 {
            self.sell_all(host, event.uuid, Some(Page::Home), None);
            return;
        }
        // Sell-by-category buttons on the Sell page.
        if page == Page::Sell && matches!(slot, 46 | 47 | 48 | 50 | 51 | 52) {
            let category = match slot { 46 => 0, 47 => 1, 48 => 2, 50 => 3, 51 => 4, _ => 5 };
            self.sell_all(host, event.uuid, Some(Page::Sell), Some(category));
            return;
        }
        // Daily contract button on the home page.
        if page == Page::Home && slot == 6 {
            self.contract_status(host, event.uuid);
            return;
        }
        // Daily reward button on the home page.
        if page == Page::Home && slot == 11 {
            self.claim_daily(host, event.uuid, true);
            return;
        }
        // Back button on the Sell page (it used to be swallowed by the sell branch below).
        if page == Page::Sell && slot == 49 {
            self.open(host, event.uuid, Page::Home);
            return;
        }
        // Clicking a displayed sellable stack sells only that stack at its configured price.
        if page == Page::Sell {
            if let (Some(inv_slot), Some(player)) = (sell_inventory_slot, host.player(event.uuid)) {
                if let Some(inventory) = player.inventory_slots(&*host) {
                    if let Some((_, stack)) = inventory.into_iter().find(|(idx, _)| *idx == inv_slot) {
                        if inv_slot <= 35 {
                        let table = price_table(&*host);
                        if let Some((index, price)) = lookup(&table, stack.item()) {
                            let units = u64::from(stack.count());
                            let now = now_secs();
                            let price = boosted_base(index, price, now);
                            let base_credit = proceeds_cents(price, self.recent_units(index, now), units);
                    let credit = if self.has_vip(event.uuid) { base_credit.saturating_mul(100 + VIP_SELL_BONUS_PERCENT) / 100 } else { base_credit };
                            if player.set_inventory_slot(host, inv_slot, None).is_ok() {
                                self.add_recent(index, units, now);
                                self.add_item_shop_xp(event.uuid, index, units);
                                self.record_sale(index, units, credit);
                                self.note_sale(event.uuid, units, credit);
                                let mut balances = self.balances.lock().unwrap_or_else(|e| e.into_inner());
                                let balance = balances.entry(event.uuid).or_insert(START_BALANCE_CENTS);
                                *balance = balance.saturating_add(credit);
                                let left = *balance;
                                drop(balances);
                                say(host, event.uuid, format!("{} Balance: {}.", msg(MSG_SELL_SUCCESS, credit), money(left)));
                                self.log(event.uuid, format!("Sold {}x {} for {}", units, pretty(CATALOG[index].0), money(credit)));
                                self.save_all(&*host);
                                self.contract_progress(host, event.uuid, index, units);
                                self.mission_event(host, event.uuid, Activity::Sold { index, units, cents: credit });
                                self.open(host, event.uuid, Page::Sell);
                            }
                        } else {
                            say(host, event.uuid, MSG_INVALID_ITEMS.to_string());
                        }
                        }
                    }
                }
            }
            return;
        }
        // Selecting an item opens a dedicated quantity menu.
        if let Some((item_id, display)) = self.buy_target(event.uuid, page, page_index, slot) {
            if let Some(session) = self.sessions.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&event.uuid) {
                session.pending_item = Some((item_id, display));
                session.return_page = Some((page, page_index));
            }
            self.open(host, event.uuid, Page::Quantity);
            return;
        }
        if page == Page::Quantity {
            let pending = self.sessions.lock().unwrap_or_else(|e| e.into_inner()).get(&event.uuid).and_then(|s| s.pending_item);
            if slot == 31 {
                if let Some((id, name)) = pending {
                    let now_favourite = self.toggle_favourite(event.uuid, id);
                    let line = if now_favourite {
                        format!("[Shop] {} added to your favourites.", name)
                    } else if self.is_favourite(event.uuid, id) {
                        "[Shop] Could not change your favourites.".to_string()
                    } else {
                        format!("[Shop] {} removed from your favourites, or your list of {} is full.", name, FAVOURITES_LIMIT)
                    };
                    say(host, event.uuid, line);
                    self.save_all(&*host);
                    self.open(host, event.uuid, Page::Quantity);
                }
                return;
            }
            let mut quantity: u64 = match slot { 10 => 1, 12 => 4, 14 => 8, 16 => 16, 29 => 32, 33 => 64, _ => 0 };
            if slot == 40 {
                if let Some((id, _)) = pending {
                    let price = current_buy_cents(id).max(1);
                    quantity = (self.balance_cents(event.uuid) / price).min(64);
                    if quantity == 0 {
                        say(host, event.uuid, "[Shop] You can't afford even one of these.".to_string());
                        return;
                    }
                }
            }
            if quantity > 0 {
                if let Some((id, name)) = pending {
                    let total = current_buy_cents(id).saturating_mul(quantity);
                    if total >= CONFIRM_ABOVE_CENTS {
                        let key = (id.to_string(), quantity);
                        let mut armed = self.armed.lock().unwrap_or_else(|e| e.into_inner());
                        if armed.get(&event.uuid) != Some(&key) {
                            armed.insert(event.uuid, key);
                            drop(armed);
                            say(host, event.uuid, format!("[Shop] Click again to confirm: {}x {} for {}.", quantity, name, money(total)));
                            return;
                        }
                        armed.remove(&event.uuid);
                    }
                    self.buy_quantity(host, event.uuid, id, name, quantity);
                }
                return;
            }
            if slot == 49 {
                let return_to = self.sessions.lock().unwrap_or_else(|e| e.into_inner()).get(&event.uuid).and_then(|s| s.return_page);
                if let Some((return_page, return_index)) = return_to { self.open_page(host, event.uuid, return_page, return_index); }
                else { self.open(host, event.uuid, Page::Buy); }
                return;
            }
        }
        if is_category(page) || page == Page::Prices {
            if slot == 53 && page_index.saturating_add(1).saturating_mul(PAGE_SIZE) < page_total(page) {
                self.open_page(host, event.uuid, page, page_index.saturating_add(1));
                return;
            }
            if slot == 45 && page_index > 0 {
                self.open_page(host, event.uuid, page, page_index - 1);
                return;
            }
        }
        let next = match (page, slot) {
            (Page::Home, 27) => Some(Page::ShopRank),
            (Page::Home, 20) => Some(Page::Buy),
            (Page::Home, 22) => Some(Page::Sell),
            (Page::Home, 4) => Some(Page::Balance),
            (Page::Home, 15) => Some(Page::History),
            (Page::Home, 29) => Some(Page::TopSellers),
            (Page::Home, 17) => Some(Page::Market),
            (Page::Home, 2) => Some(Page::Missions),
            (Page::Home, 36) => Some(Page::Stats),
            (Page::Home, 38) => Some(Page::Favourites),
            (Page::Home, 42) => Some(Page::Deals),
            (Page::Home, 31) => Some(Page::Prices),
            (Page::Home, 40) => Some(Page::Categories),
            (Page::Buy | Page::Sell | Page::Balance | Page::Prices | Page::Quantity | Page::TopSellers | Page::Market | Page::History | Page::Favourites | Page::Deals | Page::Stats | Page::Missions | Page::ShopRank, 49) => Some(Page::Home),
            (Page::Categories, 11) => Some(Page::Blocks),
            (Page::Categories, 13) => Some(Page::Ores),
            (Page::Categories, 15) => Some(Page::Food),
            (Page::Categories, 17) => Some(Page::Tools),
            (Page::Categories, 20) => Some(Page::Combat),
            (Page::Categories, 22) => Some(Page::Misc),
            (Page::Categories, 24) => Some(Page::Farmer),
            (Page::Categories, 29) => Some(Page::Hunter),
            (Page::Categories, 31) => Some(Page::Woodcutter),
            (Page::Categories, 33) => Some(Page::Fisher),
            (Page::Categories, 38) => Some(Page::Adventurer),
            (Page::Categories, 40) => Some(Page::Redstone),
            (Page::Categories, 42) => Some(Page::Enchanting),
            (Page::Categories, 44) => Some(Page::MobEggs),
            (Page::Categories, 49) => Some(Page::Home),
            (category, 49) if is_category(category) => Some(Page::Categories),
            _ => None,
        };
        if let Some(next_page) = next { self.open(host, event.uuid, next_page); }
    }
}

impl Shared {
    /// One of the shop's commands, run by a player. Every command answers with feedback in chat or a menu.
    fn run_command(&self, host: &mut dyn ServerHost, source: &CommandSource, first: &str) -> Result<i32, Box<Text>> {
        let CommandSource::Player { player, .. } = source else {
            return Err(Box::new(Text::literal("[Shop] Only players can use the shop.")));
        };
        let uuid = player.uuid();
        self.ensure_loaded(&*host);
        if first == "sellall" {
            self.sell_all(host, uuid, None, None);
            return Ok(1);
        }
        if first == "money" {
            let cents = self.balance_cents(uuid);
            say(host, uuid, format!("Balance: {}", money(cents)));
            return Ok(1);
        }
        if first == "missions" {
            self.open(host, uuid, Page::Missions);
            return Ok(1);
        }
        if first == "mystats" {
            self.open(host, uuid, Page::Stats);
            return Ok(1);
        }
        if first == "contract" {
            self.contract_status(host, uuid);
            return Ok(1);
        }
        if first == "daily" {
            self.claim_daily(host, uuid, false);
            return Ok(1);
        }
        if first == "deals" {
            self.open(host, uuid, Page::Deals);
            return Ok(1);
        }
        if first == "favourites" {
            self.open(host, uuid, Page::Favourites);
            return Ok(1);
        }
        if first == "history" {
            self.open(host, uuid, Page::History);
            return Ok(1);
        }
        if first == "topsellers" {
            self.open(host, uuid, Page::TopSellers);
            return Ok(1);
        }
        if first == "shophelp" {
            for line in [
                "[Shop] /shop or /shopgui - open the shop",
                "[Shop] /money - show your balance",
                "[Shop] /sellall - sell everything the shop buys",
                "[Shop] /topsellers - the most sold items",
                "[Shop] /history - your recent purchases and sales",
                "[Shop] /daily - claim your daily reward",
                "[Shop] /deals - today's discounted items",
                "[Shop] /favourites - your saved items",
                "[Shop] /mystats - your totals",
                "[Shop] /contract - today's contract",
                "[Shop] /missions - today's three missions",
            ] {
                say(host, uuid, line.to_string());
            }
            return Ok(1);
        }
        self.open(host, uuid, Page::Home);
        Ok(1)
    }
}

const COMMANDS: [&str; 13] = [
    "shop", "shopgui", "money", "sellall", "topsellers", "shophelp", "history", "daily", "deals",
    "favourites", "mystats", "contract", "missions",
];

/// The shop's menu: a vanilla six-row chest the mod fills. A click in it is the shop's alone.
struct ShopMenu(Arc<Shared>);

#[mod_api::sunrise_part]
impl MenuPart for ShopMenu {
    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent<'_>) -> Flow {
        let ours = self
            .0
            .sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&event.uuid)
            .is_some_and(|session| session.window == event.window);
        if ours {
            self.0.clicked(host, event);
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn menu_removed(&self, _host: &mut dyn ServerHost, event: &mut MenuRemovedEvent<'_>) {
        let mut sessions = self.0.sessions.lock().unwrap_or_else(|e| e.into_inner());
        if sessions.get(&event.uuid).is_some_and(|session| session.window == event.window) {
            sessions.remove(&event.uuid);
        }
    }
}

#[derive(Default)]
struct Mod(Arc<Shared>);

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        r.menu_part("minecraft:generic_9x6", ShopMenu(self.0.clone()));
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if WELCOME_MESSAGE {
            self.0.welcome(host, event.player);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for name in COMMANDS {
            let shared = self.0.clone();
            event.commands.push(Command::new(name).executes(move |host, source, _| shared.run_command(host, source, name)));
        }
    }
}

