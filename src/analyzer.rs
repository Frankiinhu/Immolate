//! Structured seed analysis matching `filters/analyzer.cl` and `filters/perkeo_analyzer.cl`.

use std::fmt;

use crate::cache::{RandomType, RngSource};
use crate::instance::{GameInstance, GameVersion};
use crate::items::{
    common_jokers, rare_jokers, uncommon_jokers, Card, Item, ItemType, JokerData, Pack, ShopItem,
    PLANETS, SPECTRALS, TAROTS,
};
use crate::seed::Seed;

/// Configuration for [`analyze_seed`], mirroring the constants in `filters/analyzer.cl`.
#[derive(Debug, Clone)]
pub struct AnalyzerConfig {
    pub deck: Item,
    pub stake: Item,
    pub max_ante: usize,
    pub cards_per_ante: Vec<usize>,
    pub first_reroll_queue_items: usize,
    pub second_reroll_queue_items: usize,
    pub banned_vouchers: Vec<Item>,
    pub version: GameVersion,
}

impl Default for AnalyzerConfig {
    fn default() -> Self {
        Self {
            deck: Item::RedDeck,
            stake: Item::GoldStake,
            max_ante: 8,
            cards_per_ante: vec![10, 30, 50, 50, 50, 50, 50, 50],
            first_reroll_queue_items: 6,
            second_reroll_queue_items: 3,
            banned_vouchers: vec![
                Item::MagicTrick,
                Item::Illusion,
                Item::TarotTycoon,
                Item::TarotMerchant,
                Item::PlanetTycoon,
                Item::PlanetMerchant,
            ],
            version: GameVersion::default(),
        }
    }
}

/// Extra joker rolled when a consumable is The Soul, Judgement, or Wraith.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsumableOutcome {
    pub item: Item,
    pub nested_joker: Option<(Item, Item)>, // (edition, joker)
}

/// Tag rolled for a blind along with any deterministic preview item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TagAnalysis {
    pub tag: Item,
    pub generated_item: Option<Item>,
}

/// A shop queue slot in [`AnteAnalysis`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopSlotAnalysis {
    pub index: usize,
    pub shop_item: ShopItem,
    pub nested_joker: Option<(Item, Item)>,
}

/// Contents of a single booster pack in [`AnteAnalysis`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackContents {
    Consumables(Vec<ConsumableOutcome>),
    Buffoon(Vec<JokerData>),
    Standard(Vec<Card>),
}

/// A booster pack slot in [`AnteAnalysis`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackAnalysis {
    pub pack_item: Item,
    pub info: Pack,
    pub contents: PackContents,
}

/// One reroll-queue slice for an ante (`print_reroll_queue` in `filters/analyzer.cl`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RerollQueueAnalysis {
    pub queue_index: i32,
    pub planets: Vec<Item>,
    pub tarots: Vec<ConsumableOutcome>,
    pub spectrals: Vec<ConsumableOutcome>,
    pub common_jokers: Vec<Item>,
    pub uncommon_jokers: Vec<Item>,
    pub rare_jokers: Vec<Item>,
}

/// Full analysis for a single ante.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnteAnalysis {
    pub ante: i32,
    pub boss: Item,
    pub voucher: Item,
    pub small_blind_tag: TagAnalysis,
    pub big_blind_tag: TagAnalysis,
    pub shop_queue: Vec<ShopSlotAnalysis>,
    pub reroll_queues: Vec<RerollQueueAnalysis>,
    pub packs: Vec<PackAnalysis>,
}

/// Full seed analysis returned by [`analyze_seed`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedAnalysis {
    pub seed: Seed,
    pub deck: Item,
    pub stake: Item,
    pub antes: Vec<AnteAnalysis>,
}

impl fmt::Display for SeedAnalysis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for ante in &self.antes {
            writeln!(f, "\n==ANTE {}==", ante.ante)?;
            writeln!(f, "Boss: {}", ante.boss)?;
            writeln!(f, "Voucher: {}", ante.voucher)?;
            write!(f, "Tags: ")?;
            write_tag(f, &ante.small_blind_tag)?;
            write!(f, ", ")?;
            write_tag(f, &ante.big_blind_tag)?;
            writeln!(f)?;

            writeln!(f, "Shop Queue: ")?;
            for slot in &ante.shop_queue {
                write!(f, "{}) ", slot.index)?;
                if slot.shop_item.item_type == ItemType::Joker {
                    write_joker_prefixes(f, &slot.shop_item.joker)?;
                }
                write!(f, "{}", slot.shop_item.value)?;
                if let Some((edition, joker)) = slot.nested_joker {
                    write_nested_joker(f, edition, joker)?;
                }
                writeln!(f)?;
            }

            if !ante.reroll_queues.is_empty() {
                writeln!(f, "\nReroll Queues: ")?;
                for (qi, rq) in ante.reroll_queues.iter().enumerate() {
                    if qi > 0 {
                        writeln!(f)?;
                    }
                    let idx = rq.queue_index;
                    write!(f, "Shop Planets [{idx}]: ")?;
                    write_joined(f, rq.planets.iter().map(|i| i.to_string()))?;
                    write!(f, "\nShop Tarots [{idx}]: ")?;
                    write_outcomes(f, &rq.tarots)?;
                    if !rq.spectrals.is_empty() {
                        write!(f, "\nShop Spectrals [{idx}]: ")?;
                        write_outcomes(f, &rq.spectrals)?;
                    }
                    write!(f, "\nCommon Shop Jokers [{idx}]: ")?;
                    write_joined(f, rq.common_jokers.iter().map(|i| i.to_string()))?;
                    write!(f, "\nUncommon Shop Jokers [{idx}]: ")?;
                    write_joined(f, rq.uncommon_jokers.iter().map(|i| i.to_string()))?;
                    write!(f, "\nRare Shop Jokers [{idx}]: ")?;
                    write_joined(f, rq.rare_jokers.iter().map(|i| i.to_string()))?;
                }
            }

            writeln!(f, "\n\nPacks: ")?;
            for p in &ante.packs {
                write!(f, "{}: ", p.pack_item)?;
                match &p.contents {
                    PackContents::Consumables(items) => write_outcomes(f, items)?,
                    PackContents::Buffoon(jokers) => {
                        for (i, jd) in jokers.iter().enumerate() {
                            write_joker_prefixes(f, jd)?;
                            write!(f, "{}", jd.joker)?;
                            if i + 1 != jokers.len() {
                                write!(f, ", ")?;
                            }
                        }
                    }
                    PackContents::Standard(cards) => {
                        for (i, c) in cards.iter().enumerate() {
                            write!(f, "{c}")?;
                            if i + 1 != cards.len() {
                                write!(f, ", ")?;
                            }
                        }
                    }
                }
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

fn write_tag(f: &mut fmt::Formatter<'_>, tag: &TagAnalysis) -> fmt::Result {
    write!(f, "{}", tag.tag)?;
    if let Some(item) = tag.generated_item {
        write!(f, " ({item})")?;
    }
    Ok(())
}

fn write_joker_prefixes(f: &mut fmt::Formatter<'_>, jd: &JokerData) -> fmt::Result {
    if jd.stickers.eternal {
        write!(f, "Eternal ")?;
    }
    if jd.stickers.perishable {
        write!(f, "Perishable ")?;
    }
    if jd.stickers.rental {
        write!(f, "Rental ")?;
    }
    if jd.edition != Item::NoEdition {
        write!(f, "{} ", jd.edition)?;
    }
    Ok(())
}

fn write_nested_joker(f: &mut fmt::Formatter<'_>, edition: Item, joker: Item) -> fmt::Result {
    write!(f, " (")?;
    if edition != Item::NoEdition {
        write!(f, "{edition} ")?;
    }
    write!(f, "{joker})")
}

fn write_outcomes(f: &mut fmt::Formatter<'_>, outcomes: &[ConsumableOutcome]) -> fmt::Result {
    for (i, o) in outcomes.iter().enumerate() {
        write!(f, "{}", o.item)?;
        if let Some((ed, jk)) = o.nested_joker {
            write_nested_joker(f, ed, jk)?;
        }
        if i + 1 != outcomes.len() {
            write!(f, ", ")?;
        }
    }
    Ok(())
}

fn write_joined<I: Iterator<Item = String>>(f: &mut fmt::Formatter<'_>, iter: I) -> fmt::Result {
    for (i, s) in iter.enumerate() {
        if i > 0 {
            write!(f, ", ")?;
        }
        write!(f, "{s}")?;
    }
    Ok(())
}

/// Performs a full seed analysis matching `filters/analyzer.cl`.
pub fn analyze_seed(seed: Seed, config: &AnalyzerConfig) -> SeedAnalysis {
    let mut inst = GameInstance::with_version(seed, config.version);
    inst.set_deck(config.deck);
    inst.set_stake(config.stake);
    inst.init_locks(1, false, true);

    for voucher in [
        Item::OverstockPlus,
        Item::Liquidation,
        Item::GlowUp,
        Item::RerollGlut,
        Item::OmenGlobe,
        Item::Observatory,
        Item::NachoTong,
        Item::Recyclomancy,
        Item::TarotTycoon,
        Item::PlanetTycoon,
        Item::MoneyTree,
        Item::Antimatter,
        Item::Illusion,
        Item::Petroglyph,
        Item::Retcon,
        Item::Palette,
    ] {
        inst.lock(voucher);
    }

    let ghost_deck = inst.params.deck == Item::GhostDeck;
    let mut antes = Vec::with_capacity(config.max_ante);

    for ante_idx in 1..=config.max_ante {
        let ante = ante_idx as i32;
        inst.init_unlocks(ante, false);

        let boss = inst.next_boss(ante);
        let voucher = inst.next_voucher(ante);
        if ante != 1 && !config.banned_vouchers.contains(&voucher) {
            inst.activate_voucher(voucher);
        }

        let tag1 = inst.next_tag(ante);
        let small_blind_tag = analyze_tag(&mut inst, ante, tag1, false);
        let tag2 = inst.next_tag(ante);
        let big_blind_tag = analyze_tag(&mut inst, ante, tag2, true);
        inst.next_orbital_tag(); // burn call on Boss Blind

        let cards_count = config.cards_per_ante.get(ante_idx - 1).copied().unwrap_or(50);
        let mut shop_queue = Vec::with_capacity(cards_count);
        for q in 1..=cards_count {
            let shop_item = inst.next_shop_item(ante);
            let nested_joker =
                if shop_item.item_type != ItemType::PlayingCard && shop_item.item_type != ItemType::Joker {
                    analyze_consumable(&mut inst, ante, shop_item.value)
                } else {
                    None
                };
            shop_queue.push(ShopSlotAnalysis {
                index: q,
                shop_item,
                nested_joker,
            });
        }

        let mut reroll_queues = Vec::new();
        if config.first_reroll_queue_items > 0 {
            reroll_queues.push(analyze_reroll_queue(
                &mut inst,
                ante,
                ghost_deck,
                config.first_reroll_queue_items,
                1,
            ));
            if config.second_reroll_queue_items > 0 {
                reroll_queues.push(analyze_reroll_queue(
                    &mut inst,
                    ante,
                    ghost_deck,
                    config.second_reroll_queue_items,
                    2,
                ));
            }
        }

        let num_packs = if ante == 1 { 4 } else { 6 };
        let mut packs = Vec::with_capacity(num_packs);
        for _ in 0..num_packs {
            let pack_item = inst.next_pack(ante);
            let info = pack_item.pack_info().expect("next_pack always returns a booster pack");
            let contents = match info.pack_type {
                Item::CelestialPack => {
                    let cards = inst.celestial_pack(info.size, ante);
                    PackContents::Consumables(
                        cards
                            .into_iter()
                            .map(|c| ConsumableOutcome {
                                item: c,
                                nested_joker: analyze_consumable(&mut inst, ante, c),
                            })
                            .collect(),
                    )
                }
                Item::ArcanaPack => {
                    let cards = inst.arcana_pack(info.size, ante);
                    PackContents::Consumables(
                        cards
                            .into_iter()
                            .map(|c| ConsumableOutcome {
                                item: c,
                                nested_joker: analyze_consumable(&mut inst, ante, c),
                            })
                            .collect(),
                    )
                }
                Item::SpectralPack => {
                    let cards = inst.spectral_pack(info.size, ante);
                    PackContents::Consumables(
                        cards
                            .into_iter()
                            .map(|c| ConsumableOutcome {
                                item: c,
                                nested_joker: analyze_consumable(&mut inst, ante, c),
                            })
                            .collect(),
                    )
                }
                Item::BuffoonPack => {
                    PackContents::Buffoon(inst.buffoon_pack_detailed(info.size, ante))
                }
                Item::StandardPack => PackContents::Standard(inst.standard_pack(info.size, ante)),
                _ => PackContents::Standard(Vec::new()),
            };
            packs.push(PackAnalysis {
                pack_item,
                info,
                contents,
            });
        }

        antes.push(AnteAnalysis {
            ante,
            boss,
            voucher,
            small_blind_tag,
            big_blind_tag,
            shop_queue,
            reroll_queues,
            packs,
        });
    }

    SeedAnalysis {
        seed,
        deck: config.deck,
        stake: config.stake,
        antes,
    }
}

fn analyze_tag(inst: &mut GameInstance, ante: i32, tag: Item, is_big_blind: bool) -> TagAnalysis {
    let orbital = inst.next_orbital_tag();
    let tag_ante = if is_big_blind { ante + 1 } else { ante };
    let generated_item = match tag {
        Item::OrbitalTag => Some(orbital),
        Item::VoucherTag => Some(inst.next_voucher_from_tag(ante)),
        Item::RareTag => Some(inst.next_joker(RngSource::RareTag, tag_ante)),
        Item::UncommonTag => Some(inst.next_joker(RngSource::UncommonTag, tag_ante)),
        _ => None,
    };
    TagAnalysis {
        tag,
        generated_item,
    }
}

fn analyze_consumable(inst: &mut GameInstance, ante: i32, item: Item) -> Option<(Item, Item)> {
    let src = match item {
        Item::TheSoul => RngSource::Soul,
        Item::Judgement => RngSource::Judgement,
        Item::Wraith => RngSource::Wraith,
        _ => return None,
    };
    let edition = inst.next_joker_edition(src, ante);
    let joker = inst.next_joker(src, ante);
    Some((edition, joker))
}

fn analyze_reroll_queue(
    inst: &mut GameInstance,
    ante: i32,
    ghost_deck: bool,
    items_to_show: usize,
    queue_index: i32,
) -> RerollQueueAnalysis {
    let planets = (0..items_to_show)
        .map(|_| inst.randchoice_resample(RandomType::Planet, RngSource::Shop, ante, &PLANETS, queue_index))
        .collect();
    let tarots = (0..items_to_show)
        .map(|_| {
            let item = inst.randchoice_resample(RandomType::Tarot, RngSource::Shop, ante, &TAROTS, queue_index);
            ConsumableOutcome {
                item,
                nested_joker: analyze_consumable(inst, ante, item),
            }
        })
        .collect();
    let spectrals = if ghost_deck {
        (0..items_to_show / 2)
            .map(|_| {
                let item = inst.randchoice_resample(
                    RandomType::Spectral,
                    RngSource::Shop,
                    ante,
                    &SPECTRALS,
                    queue_index,
                );
                ConsumableOutcome {
                    item,
                    nested_joker: analyze_consumable(inst, ante, item),
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    let common_pool = common_jokers(inst.version);
    let uncommon_pool = uncommon_jokers(inst.version);
    let rare_pool = rare_jokers(inst.version);

    let common_jokers = (0..items_to_show)
        .map(|_| inst.randchoice_resample(RandomType::JokerCommon, RngSource::Shop, ante, common_pool, queue_index))
        .collect();
    let uncommon_jokers = (0..items_to_show)
        .map(|_| inst.randchoice_resample(RandomType::JokerUncommon, RngSource::Shop, ante, uncommon_pool, queue_index))
        .collect();
    let rare_jokers = (0..items_to_show)
        .map(|_| inst.randchoice_resample(RandomType::JokerRare, RngSource::Shop, ante, rare_pool, queue_index))
        .collect();

    RerollQueueAnalysis {
        queue_index,
        planets,
        tarots,
        spectrals,
        common_jokers,
        uncommon_jokers,
        rare_jokers,
    }
}

// ============================================================================
// Perkeo Analyzer (consumable generator queues from `filters/perkeo_analyzer.cl`)
// ============================================================================

/// Configuration for [`analyze_consumable_queues`], matching `filters/perkeo_analyzer.cl`.
#[derive(Debug, Clone)]
pub struct PerkeoAnalyzerConfig {
    pub max_ante: usize,
    pub wraith_per_ante: Vec<usize>,
    pub judgement_per_ante: Vec<usize>,
    pub sixth_sense_per_ante: Vec<usize>,
    pub seance_per_ante: Vec<usize>,
    pub vagabond_per_ante: Vec<usize>,
    pub superposition_per_ante: Vec<usize>,
    pub purple_seal_per_ante: Vec<usize>,
    pub cartomancer_per_ante: Vec<usize>,
    pub emperor_per_ante: Vec<usize>,
    pub priestess_per_ante: Vec<usize>,
    pub riff_raff_per_ante: Vec<usize>,
    pub version: GameVersion,
}

impl Default for PerkeoAnalyzerConfig {
    fn default() -> Self {
        Self {
            max_ante: 8,
            wraith_per_ante: vec![1; 8],
            judgement_per_ante: vec![1, 2, 2, 2, 2, 2, 2, 2],
            sixth_sense_per_ante: vec![2, 3, 3, 3, 3, 3, 3, 3],
            seance_per_ante: vec![2, 3, 3, 3, 3, 3, 3, 3],
            vagabond_per_ante: vec![104, 6, 6, 4, 2, 1, 0, 0],
            superposition_per_ante: vec![0, 3, 2, 1, 0, 0, 0, 0],
            purple_seal_per_ante: vec![2, 2, 3, 4, 5, 5, 5, 5],
            cartomancer_per_ante: vec![2, 3, 3, 3, 3, 3, 3, 3],
            emperor_per_ante: vec![2; 8],
            priestess_per_ante: vec![2; 8],
            riff_raff_per_ante: vec![4, 6, 6, 6, 6, 6, 6, 6],
            version: GameVersion::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratorQueue {
    pub source: RngSource,
    /// `(edition, item)` for joker generators or `(Item::NoEdition, item)` for consumables.
    pub items: Vec<(Item, Item)>,
    pub rerolls: Vec<Vec<Item>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnteQueues {
    pub ante: i32,
    pub queues: Vec<GeneratorQueue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumableQueuesAnalysis {
    pub seed: Seed,
    pub antes: Vec<AnteQueues>,
}

impl fmt::Display for ConsumableQueuesAnalysis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for ante in &self.antes {
            writeln!(f, "\n==ANTE {}==", ante.ante)?;
            for q in &ante.queues {
                writeln!(f, "{}: ", q.source.display_name())?;
                for (i, &(ed, item)) in q.items.iter().enumerate() {
                    if ed != Item::NoEdition {
                        write!(f, "{ed} ")?;
                    }
                    write!(f, "{item}")?;
                    if i + 1 != q.items.len() {
                        write!(f, ", ")?;
                    }
                }
                for (ri, r_list) in q.rerolls.iter().enumerate() {
                    write!(f, "\nRerolls [{}]: ", ri + 1)?;
                    write_joined(f, r_list.iter().map(|i| i.to_string()))?;
                }
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

/// Analyzes consumable & joker generator queues matching `filters/perkeo_analyzer.cl`.
pub fn analyze_consumable_queues(
    seed: Seed,
    config: &PerkeoAnalyzerConfig,
) -> ConsumableQueuesAnalysis {
    let mut inst = GameInstance::with_version(seed, config.version);
    let mut antes = Vec::with_capacity(config.max_ante);

    for ante_idx in 1..=config.max_ante {
        let ante = ante_idx as i32;
        inst.init_unlocks(ante, false);
        let mut queues = Vec::new();
        let idx = ante_idx - 1;

        let get = |v: &[usize]| v.get(idx).copied().unwrap_or(0);

        push_opt(&mut queues, gen_jokers(&mut inst, RngSource::Wraith, ante, get(&config.wraith_per_ante)));
        push_opt(&mut queues, gen_jokers(&mut inst, RngSource::Judgement, ante, get(&config.judgement_per_ante)));
        push_opt(&mut queues, gen_jokers(&mut inst, RngSource::RiffRaff, ante, get(&config.riff_raff_per_ante)));

        push_opt(&mut queues, gen_spectrals(&mut inst, RngSource::Seance, ante, get(&config.seance_per_ante)));
        push_opt(&mut queues, gen_spectrals(&mut inst, RngSource::SixthSense, ante, get(&config.sixth_sense_per_ante)));

        push_opt(&mut queues, gen_tarots(&mut inst, RngSource::Vagabond, ante, get(&config.vagabond_per_ante)));
        push_opt(&mut queues, gen_tarots(&mut inst, RngSource::Superposition, ante, get(&config.superposition_per_ante)));
        push_opt(&mut queues, gen_tarots(&mut inst, RngSource::PurpleSeal, ante, get(&config.purple_seal_per_ante)));
        push_opt(&mut queues, gen_tarots(&mut inst, RngSource::Cartomancer, ante, get(&config.cartomancer_per_ante)));
        push_opt(&mut queues, gen_tarots(&mut inst, RngSource::Emperor, ante, get(&config.emperor_per_ante)));

        push_opt(&mut queues, gen_planets(&mut inst, RngSource::HighPriestess, ante, get(&config.priestess_per_ante)));

        antes.push(AnteQueues { ante, queues });
    }

    ConsumableQueuesAnalysis { seed, antes }
}

fn push_opt(vec: &mut Vec<GeneratorQueue>, q: Option<GeneratorQueue>) {
    if let Some(q) = q {
        vec.push(q);
    }
}

fn unpack_count_and_rerolls(raw: usize) -> (usize, usize) {
    if raw > 100 {
        let reroll_queues = raw / 100;
        (raw - reroll_queues * 100, reroll_queues)
    } else {
        (raw, 0)
    }
}

fn gen_jokers(
    inst: &mut GameInstance,
    source: RngSource,
    ante: i32,
    raw: usize,
) -> Option<GeneratorQueue> {
    if raw == 0 {
        return None;
    }
    let (count, reroll_queues) = unpack_count_and_rerolls(raw);
    let items = (0..count)
        .map(|_| {
            let joker = inst.next_joker(source, ante);
            let edition = inst.next_joker_edition(source, ante);
            (edition, joker)
        })
        .collect();
    let mut rerolls = Vec::new();
    if source == RngSource::Wraith && reroll_queues > 0 {
        let pool = rare_jokers(inst.version);
        let reroll_len = if count > 2 { count / 2 } else { 1 };
        for q_idx in 1..=reroll_queues as i32 {
            rerolls.push(
                (0..reroll_len)
                    .map(|_| inst.randchoice_resample(RandomType::JokerRare, source, ante, pool, q_idx))
                    .collect(),
            );
        }
    }
    Some(GeneratorQueue {
        source,
        items,
        rerolls,
    })
}

fn gen_tarots(
    inst: &mut GameInstance,
    source: RngSource,
    ante: i32,
    raw: usize,
) -> Option<GeneratorQueue> {
    if raw == 0 {
        return None;
    }
    let (count, reroll_queues) = unpack_count_and_rerolls(raw);
    let items = (0..count)
        .map(|_| (Item::NoEdition, inst.next_tarot(source, ante, false)))
        .collect();
    let reroll_len = if count > 2 { count / 2 } else { 1 };
    let rerolls = (1..=reroll_queues as i32)
        .map(|q_idx| {
            (0..reroll_len)
                .map(|_| inst.randchoice_resample(RandomType::Tarot, source, ante, &TAROTS, q_idx))
                .collect()
        })
        .collect();
    Some(GeneratorQueue {
        source,
        items,
        rerolls,
    })
}

fn gen_planets(
    inst: &mut GameInstance,
    source: RngSource,
    ante: i32,
    raw: usize,
) -> Option<GeneratorQueue> {
    if raw == 0 {
        return None;
    }
    let (count, reroll_queues) = unpack_count_and_rerolls(raw);
    let items = (0..count)
        .map(|_| (Item::NoEdition, inst.next_planet(source, ante, false)))
        .collect();
    let reroll_len = if count > 2 { count / 2 } else { 1 };
    let rerolls = (1..=reroll_queues as i32)
        .map(|q_idx| {
            (0..reroll_len)
                .map(|_| inst.randchoice_resample(RandomType::Planet, source, ante, &PLANETS, q_idx))
                .collect()
        })
        .collect();
    Some(GeneratorQueue {
        source,
        items,
        rerolls,
    })
}

fn gen_spectrals(
    inst: &mut GameInstance,
    source: RngSource,
    ante: i32,
    raw: usize,
) -> Option<GeneratorQueue> {
    if raw == 0 {
        return None;
    }
    let (count, reroll_queues) = unpack_count_and_rerolls(raw);
    let items = (0..count)
        .map(|_| (Item::NoEdition, inst.next_spectral(source, ante, false)))
        .collect();
    let reroll_len = if count > 2 { count / 2 } else { 1 };
    let rerolls = (1..=reroll_queues as i32)
        .map(|q_idx| {
            (0..reroll_len)
                .map(|_| inst.randchoice_resample(RandomType::Spectral, source, ante, &SPECTRALS, q_idx))
                .collect()
        })
        .collect();
    Some(GeneratorQueue {
        source,
        items,
        rerolls,
    })
}
