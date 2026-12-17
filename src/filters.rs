//! Native Rust ports of all built-in filters in `filters/*.cl`.

use crate::analyzer::{
    analyze_consumable_queues, analyze_seed, AnalyzerConfig, PerkeoAnalyzerConfig,
};
use crate::cache::{NodeSegment, RandomType, RngSource};
use crate::instance::GameInstance;
use crate::items::{Item, ItemType, Rarity};
use crate::search::Filter;

/// All built-in filters shipped in `filters/*.cl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinFilter {
    Analyzer,
    BadSeeds,
    BuggyErratic,
    BuggySeeds,
    Cavendish,
    CryptidDejaVu,
    DoubleLegendary,
    DoubleOrbital,
    EmperorFool,
    ErraticFlushFive,
    ErraticRanks,
    ErraticSuits,
    Eternal,
    FourDeadlyJokers,
    HighScoreDemo,
    LegendarySkip,
    LongestJokerName,
    LowPercent,
    MaxCashAnte1,
    MostJokers,
    OrbitalTest,
    PerkeoAnalyzer,
    PerkeoObservatory,
    Purchaseless,
    RedPolyGlass,
    ShowmanDoubleLegendary,
    ShowmanEmperorFool,
    Speedrun,
    SpeedrunSkipless,
    StraightFlushes,
}

impl BuiltinFilter {
    pub const ALL: &'static [(&'static str, BuiltinFilter)] = &[
        ("analyzer", Self::Analyzer),
        ("bad_seeds", Self::BadSeeds),
        ("buggy_erratic", Self::BuggyErratic),
        ("buggy_seeds", Self::BuggySeeds),
        ("cavendish", Self::Cavendish),
        ("cryptid_deja_vu", Self::CryptidDejaVu),
        ("double_legendary", Self::DoubleLegendary),
        ("double_orbital", Self::DoubleOrbital),
        ("emperor_fool", Self::EmperorFool),
        ("erratic_flush_five", Self::ErraticFlushFive),
        ("erratic_ranks", Self::ErraticRanks),
        ("erratic_suits", Self::ErraticSuits),
        ("eternal", Self::Eternal),
        ("four_deadly_jokers", Self::FourDeadlyJokers),
        ("high_score_demo", Self::HighScoreDemo),
        ("legendary_skip", Self::LegendarySkip),
        ("longest_joker_name", Self::LongestJokerName),
        ("low_percent", Self::LowPercent),
        ("max_cash_ante_1", Self::MaxCashAnte1),
        ("most_jokers", Self::MostJokers),
        ("orbital_test", Self::OrbitalTest),
        ("perkeo_analyzer", Self::PerkeoAnalyzer),
        ("perkeo_observatory", Self::PerkeoObservatory),
        ("purchaseless", Self::Purchaseless),
        ("red_poly_glass", Self::RedPolyGlass),
        ("showman_double_legendary", Self::ShowmanDoubleLegendary),
        ("showman_emperor_fool", Self::ShowmanEmperorFool),
        ("speedrun", Self::Speedrun),
        ("speedrun_skipless", Self::SpeedrunSkipless),
        ("straight_flushes", Self::StraightFlushes),
    ];

    /// Looks up a built-in filter by its `.cl` stem name (e.g. `"erratic_flush_five"`).
    pub fn from_name(name: &str) -> Option<Self> {
        let lower = name.trim().to_ascii_lowercase();
        Self::ALL
            .iter()
            .find(|&&(n, _)| n == lower)
            .map(|&(_, f)| f)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Analyzer => "analyzer",
            Self::BadSeeds => "bad_seeds",
            Self::BuggyErratic => "buggy_erratic",
            Self::BuggySeeds => "buggy_seeds",
            Self::Cavendish => "cavendish",
            Self::CryptidDejaVu => "cryptid_deja_vu",
            Self::DoubleLegendary => "double_legendary",
            Self::DoubleOrbital => "double_orbital",
            Self::EmperorFool => "emperor_fool",
            Self::ErraticFlushFive => "erratic_flush_five",
            Self::ErraticRanks => "erratic_ranks",
            Self::ErraticSuits => "erratic_suits",
            Self::Eternal => "eternal",
            Self::FourDeadlyJokers => "four_deadly_jokers",
            Self::HighScoreDemo => "high_score_demo",
            Self::LegendarySkip => "legendary_skip",
            Self::LongestJokerName => "longest_joker_name",
            Self::LowPercent => "low_percent",
            Self::MaxCashAnte1 => "max_cash_ante_1",
            Self::MostJokers => "most_jokers",
            Self::OrbitalTest => "orbital_test",
            Self::PerkeoAnalyzer => "perkeo_analyzer",
            Self::PerkeoObservatory => "perkeo_observatory",
            Self::Purchaseless => "purchaseless",
            Self::RedPolyGlass => "red_poly_glass",
            Self::ShowmanDoubleLegendary => "showman_double_legendary",
            Self::ShowmanEmperorFool => "showman_emperor_fool",
            Self::Speedrun => "speedrun",
            Self::SpeedrunSkipless => "speedrun_skipless",
            Self::StraightFlushes => "straight_flushes",
        }
    }
}

impl Filter for BuiltinFilter {
    fn evaluate(&self, inst: &mut GameInstance) -> i64 {
        match self {
            Self::Analyzer => {
                let mut cfg = AnalyzerConfig::default();
                cfg.version = inst.version;
                let report = analyze_seed(inst.seed, &cfg);
                print!("{report}");
                0
            }
            Self::PerkeoAnalyzer => {
                let mut cfg = PerkeoAnalyzerConfig::default();
                cfg.version = inst.version;
                let report = analyze_consumable_queues(inst.seed, &cfg);
                print!("{report}");
                0
            }
            Self::BadSeeds => eval_bad_seeds(inst),
            Self::BuggyErratic => eval_buggy_erratic(inst),
            Self::BuggySeeds => eval_buggy_seeds(inst),
            Self::Cavendish => eval_cavendish(inst),
            Self::CryptidDejaVu => eval_cryptid_deja_vu(inst),
            Self::DoubleLegendary => eval_double_legendary(inst),
            Self::DoubleOrbital => eval_double_orbital(inst),
            Self::EmperorFool => eval_emperor_fool(inst),
            Self::ErraticFlushFive => eval_erratic_flush_five(inst),
            Self::ErraticRanks => eval_erratic_ranks(inst),
            Self::ErraticSuits => eval_erratic_suits(inst),
            Self::Eternal => eval_eternal(inst),
            Self::FourDeadlyJokers => eval_four_deadly_jokers(inst),
            Self::HighScoreDemo => eval_high_score_demo(inst),
            Self::LegendarySkip => eval_legendary_skip(inst),
            Self::LongestJokerName => eval_longest_joker_name(inst),
            Self::LowPercent => eval_low_percent(inst),
            Self::MaxCashAnte1 => eval_max_cash_ante_1(inst),
            Self::MostJokers => eval_most_jokers(inst),
            Self::OrbitalTest => eval_orbital_test(inst),
            Self::PerkeoObservatory => eval_perkeo_observatory(inst),
            Self::Purchaseless => eval_purchaseless(inst),
            Self::RedPolyGlass => eval_red_poly_glass(inst),
            Self::ShowmanDoubleLegendary => eval_showman_double_legendary(inst),
            Self::ShowmanEmperorFool => eval_showman_emperor_fool(inst),
            Self::Speedrun => eval_speedrun(inst),
            Self::SpeedrunSkipless => eval_speedrun_skipless(inst),
            Self::StraightFlushes => eval_straight_flushes(inst),
        }
    }
}

pub fn eval_bad_seeds(inst: &mut GameInstance) -> i64 {
    fn non_common(inst: &mut GameInstance, src: RngSource, ante: i32, count: usize) -> i64 {
        let mut total = 0;
        for _ in 0..count {
            if inst.next_joker_rarity(src, ante) != Rarity::Common {
                total += 1;
            }
        }
        total
    }

    let mut score = 10i64;
    for ante in 1..=4 {
        score -= non_common(inst, RngSource::Shop, ante, if ante == 1 { 6 } else { 12 });
        score -= non_common(inst, RngSource::Buffoon, ante, 4);
        score -= non_common(inst, RngSource::Judgement, ante, 1);
        if score <= 0 {
            return 0;
        }
    }
    score
}

pub fn eval_buggy_erratic(inst: &mut GameInstance) -> i64 {
    let node = inst.get_node_child(&[NodeSegment::Type(RandomType::Erratic)]);
    if (0.0..=1.0).contains(&node) {
        0
    } else {
        1
    }
}

pub fn eval_buggy_seeds(inst: &mut GameInstance) -> i64 {
    if (0.0..=1.0).contains(&inst.hashed_seed) {
        0
    } else {
        1
    }
}

pub fn eval_cavendish(inst: &mut GameInstance) -> i64 {
    fn check_next_pack(inst: &mut GameInstance, ante: i32, target: Item) -> bool {
        let Some(pack) = inst.next_pack(ante).pack_info() else {
            return false;
        };
        if pack.pack_type != Item::BuffoonPack {
            return false;
        }
        inst.buffoon_pack(pack.size, ante).contains(&target)
    }

    let mut has_gros_michel = false;
    if inst.next_shop_item(1).value == Item::GrosMichel {
        has_gros_michel = true;
    }
    if inst.next_shop_item(1).value == Item::GrosMichel {
        has_gros_michel = true;
    }
    if check_next_pack(inst, 1, Item::GrosMichel) {
        has_gros_michel = true;
    }
    if check_next_pack(inst, 1, Item::GrosMichel) {
        has_gros_michel = true;
    }

    if !has_gros_michel || !inst.gros_michel_extinct() {
        return 0;
    }

    let mut has_cavendish = false;
    if inst.next_shop_item(1).value == Item::Cavendish {
        has_cavendish = true;
    }
    if inst.next_shop_item(1).value == Item::Cavendish {
        has_cavendish = true;
    }
    if check_next_pack(inst, 1, Item::Cavendish) {
        has_cavendish = true;
    }
    if check_next_pack(inst, 1, Item::Cavendish) {
        has_cavendish = true;
    }

    i64::from(has_cavendish)
}

pub fn eval_cryptid_deja_vu(inst: &mut GameInstance) -> i64 {
    let ante = 1;
    for _ in 0..2 {
        if let Some(pack) = inst.next_pack(ante).pack_info() {
            if pack.pack_type == Item::SpectralPack && pack.choices == 2 {
                let cards = inst.spectral_pack(pack.size, ante);
                let has_cryptid = cards.contains(&Item::Cryptid);
                let has_deja_vu = cards.contains(&Item::DejaVu);
                if has_cryptid && has_deja_vu {
                    return 1;
                }
            }
        }
    }
    0
}

pub fn eval_double_legendary(inst: &mut GameInstance) -> i64 {
    let mut score = 0i64;
    inst.next_pack(1); // first pack is always Buffoon Pack in 1.0.1f
    for _ in 1..=3 {
        let Some(pack) = inst.next_pack(1).pack_info() else {
            continue;
        };
        let cards = match pack.pack_type {
            Item::ArcanaPack => inst.arcana_pack(pack.size, 1),
            Item::SpectralPack => inst.spectral_pack(pack.size, 1),
            _ => continue,
        };
        for c in cards {
            if c == Item::TheSoul {
                score += 1;
            }
        }
    }
    score / 2
}

pub fn eval_double_orbital(inst: &mut GameInstance) -> i64 {
    let selected_hand = Item::Straight;
    inst.init_locks(2, false, true);
    if inst.next_tag(2) != Item::OrbitalTag || inst.next_tag(2) != Item::OrbitalTag {
        return 0;
    }
    for _ in 0..3 {
        inst.next_orbital_tag();
    }
    if inst.next_orbital_tag() != selected_hand || inst.next_orbital_tag() != selected_hand {
        1
    } else {
        2
    }
}

pub fn eval_emperor_fool(inst: &mut GameInstance) -> i64 {
    let mut best_ante = 0i64;
    let mut best_score = 0i64;
    for ante in 1..=8 {
        let mut score = 0i64;
        loop {
            let first = inst.next_tarot(RngSource::Emperor, ante, false);
            let second = inst.next_tarot(RngSource::Emperor, ante, false);
            if first == Item::TheFool || second == Item::TheFool {
                score += 1;
            } else {
                break;
            }
        }
        if score >= best_score {
            best_ante = ante as i64;
            best_score = score;
        }
    }
    best_score * 10 + best_ante
}

pub fn eval_erratic_flush_five(inst: &mut GameInstance) -> i64 {
    inst.set_deck(Item::ErraticDeck);
    let mut scores = [0i64; 52];
    for card in inst.init_deck() {
        if let Some(idx) = card.card_index() {
            scores[idx] += 1;
        }
    }
    scores.into_iter().max().unwrap_or(0)
}

pub fn eval_erratic_ranks(inst: &mut GameInstance) -> i64 {
    inst.set_deck(Item::ErraticDeck);
    let mut scores = [0i64; 13];
    for card in inst.init_deck() {
        if let Some(idx) = card.rank().rank_index() {
            scores[idx] += 1;
        }
    }
    scores.into_iter().max().unwrap_or(0)
}

pub fn eval_erratic_suits(inst: &mut GameInstance) -> i64 {
    inst.set_deck(Item::ErraticDeck);
    let mut scores = [0i64; 4];
    for card in inst.init_deck() {
        match card.suit() {
            Item::Spades => scores[0] += 1,
            Item::Diamonds => scores[1] += 1,
            Item::Clubs => scores[2] += 1,
            Item::Hearts => scores[3] += 1,
            _ => {}
        }
    }
    scores.into_iter().max().unwrap_or(0)
}

pub fn eval_eternal(inst: &mut GameInstance) -> i64 {
    inst.set_stake(Item::BlackStake);
    let jkr1 = inst.next_shop_item(1);
    let jkr2 = inst.next_shop_item(1);
    i64::from(
        jkr1.item_type == ItemType::Joker
            && jkr2.item_type == ItemType::Joker
            && jkr1.joker.stickers.eternal
            && jkr2.joker.stickers.eternal,
    )
}

pub fn eval_four_deadly_jokers(inst: &mut GameInstance) -> i64 {
    let mut suitable_pack = false;
    for _ in 0..2 {
        if let Some(pack) = inst.next_pack(1).pack_info() {
            if pack.pack_type == Item::BuffoonPack && pack.size == 4 {
                suitable_pack = true;
                break;
            }
        }
    }
    if !suitable_pack {
        return 0;
    }
    let jokers = inst.buffoon_pack(4, 1);
    let has_greedy = i64::from(jokers.contains(&Item::GreedyJoker));
    let has_lusty = i64::from(jokers.contains(&Item::LustyJoker));
    let has_wrathful = i64::from(jokers.contains(&Item::WrathfulJoker));
    let has_gluttonous = i64::from(jokers.contains(&Item::GluttonousJoker));
    1 + has_greedy + has_lusty + has_wrathful + has_gluttonous
}

pub fn eval_high_score_demo(inst: &mut GameInstance) -> i64 {
    let mut passed_filters = 0i64;
    if inst.next_tag(1) != Item::CouponTag {
        return passed_filters;
    }
    passed_filters += 1;

    let mut pack1 = inst.next_pack(1).pack_info().unwrap();
    let mut pack2 = inst.next_pack(1).pack_info().unwrap();
    if pack1.pack_type != Item::StandardPack {
        std::mem::swap(&mut pack1, &mut pack2);
    }
    if pack1.pack_type != Item::StandardPack || pack2.pack_type != Item::SpectralPack {
        return passed_filters;
    }
    let standard_cards = pack1.size;
    let spectral_cards = pack2.size;
    let is_mega_spectral = pack2.choices == 2;
    passed_filters += 1;

    let mut has_red_poly = false;
    for _ in 0..standard_cards {
        let edi = inst.standard_edition(1);
        let seal = inst.standard_seal(1);
        let rank = inst.standard_base(1).rank();
        if edi == Item::Polychrome && seal == Item::RedSeal && rank <= Item::Rank5 {
            has_red_poly = true;
            break;
        }
    }
    if !has_red_poly {
        return passed_filters;
    }
    passed_filters += 1;

    let mut has_ankh = false;
    let mut has_ecto = false;
    for _ in 0..spectral_cards {
        let spectral = inst.next_spectral(RngSource::Spectral, 1, true);
        if spectral == Item::Ankh {
            has_ankh = true;
        }
        if spectral == Item::Ectoplasm {
            has_ecto = true;
        }
    }
    if !has_ankh {
        return passed_filters;
    }
    let extra_filter_passed = has_ecto && is_mega_spectral;
    passed_filters += 1;

    let jkr1 = inst.shop_joker(1);
    let jkr2 = inst.shop_joker(1);
    if jkr1 == Item::Brainstorm || jkr2 == Item::Brainstorm {
        passed_filters += 1;
    }
    if (jkr1 == Item::InvisibleJoker && jkr2 == Item::Brainstorm)
        || (jkr1 == Item::Brainstorm && jkr2 == Item::InvisibleJoker)
    {
        return if extra_filter_passed { 1000 } else { 999 };
    }
    passed_filters
}

pub fn eval_legendary_skip(inst: &mut GameInstance) -> i64 {
    let first_tag = inst.next_tag(1);
    let second_tag = inst.next_tag(1);
    if first_tag != Item::CharmTag && second_tag != Item::CharmTag {
        return 0;
    }
    i64::from(inst.arcana_pack(5, 1).contains(&Item::TheSoul))
}

pub fn eval_longest_joker_name(inst: &mut GameInstance) -> i64 {
    inst.set_stake(Item::GoldStake);
    for _ in 0..2 {
        let jkr = inst.next_shop_item(1);
        if jkr.item_type == ItemType::Joker
            && jkr.value == Item::DelayedGratification
            && jkr.joker.edition == Item::Polychrome
            && jkr.joker.stickers.perishable
            && jkr.joker.stickers.rental
        {
            return 1;
        }
    }
    0
}

pub fn eval_low_percent(inst: &mut GameInstance) -> i64 {
    inst.init_locks(1, false, true);
    let mut passed_filters = 0i64;
    let tag1 = inst.next_tag(1);
    let tag2 = inst.next_tag(1);
    if tag1 != Item::CharmTag && tag2 != Item::CharmTag {
        return passed_filters;
    }
    passed_filters += 1;

    if !inst.arcana_pack(5, 1).contains(&Item::Judgement) {
        return passed_filters;
    }
    passed_filters += 1;

    let mut has_banner = false;
    let mut has_plus_mult = false;
    let mut has_x_mult = false;
    for i in 0..3 {
        let jkr = inst.next_joker(RngSource::Judgement, 1);
        if jkr == Item::Banner {
            has_banner = true;
        }
        if matches!(
            jkr,
            Item::Fibonacci | Item::GrosMichel | Item::Misprint | Item::Popcorn
        ) {
            has_plus_mult = true;
        }
        if matches!(
            jkr,
            Item::Ramen | Item::BaseballCard | Item::Throwback | Item::Brainstorm
        ) {
            has_x_mult = true;
        }
        if i == 2 && has_banner && has_plus_mult && !has_x_mult {
            let jkr2 = inst.next_joker(RngSource::Judgement, 2);
            if matches!(
                jkr2,
                Item::Ramen | Item::BaseballCard | Item::Throwback | Item::Brainstorm
            ) {
                has_x_mult = true;
            }
        }
    }
    if !has_banner || !has_plus_mult || !has_x_mult {
        return passed_filters;
    }
    999
}

pub fn eval_max_cash_ante_1(inst: &mut GameInstance) -> i64 {
    let mut passed_filters = 0i64;
    if inst.next_tag(1) != Item::CharmTag {
        return passed_filters;
    }
    if inst.next_tag(1) != Item::EconomyTag {
        return passed_filters;
    }
    passed_filters += 1;

    let mut has_hermit = false;
    let mut has_emperor = false;
    for card in inst.arcana_pack(5, 1) {
        if card == Item::TheHermit {
            has_hermit = true;
        } else if card == Item::TheEmperor {
            has_emperor = true;
        } else {
            inst.lock(card);
        }
    }
    if !(has_hermit && has_emperor) {
        return passed_filters;
    }
    passed_filters += 1;

    let emp1 = inst.next_tarot(RngSource::Emperor, 1, false);
    let emp2 = inst.next_tarot(RngSource::Emperor, 1, false);
    if emp1 != Item::TheHermit && emp2 != Item::TheHermit {
        return passed_filters;
    }

    let mut bonus_points = false;
    if (emp1 == Item::Judgement || emp2 == Item::Judgement)
        && inst.next_joker(RngSource::Judgement, 1) == Item::DietCola
    {
        bonus_points = true;
    }

    let deck = inst.shuffle_deck(1);
    let hand = &deck[44..52];
    let is_strush = has_straight_flush(hand);
    if is_strush {
        if bonus_points {
            1000
        } else {
            999
        }
    } else {
        900 + i64::from(bonus_points)
    }
}

pub fn eval_most_jokers(inst: &mut GameInstance) -> i64 {
    inst.set_deck(Item::GhostDeck);
    let ante = 1;
    if inst.next_joker(RngSource::Soul, ante) != Item::Perkeo {
        return 0;
    }

    let mut soul_pack_index = -1i64;
    for pack_index in 1..=4 {
        let Some(pack) = inst.next_pack(ante).pack_info() else {
            continue;
        };
        let cards = match pack.pack_type {
            Item::ArcanaPack => inst.arcana_pack(pack.size, ante),
            Item::SpectralPack => inst.spectral_pack(pack.size, ante),
            _ => continue,
        };
        if cards.contains(&Item::TheSoul) {
            soul_pack_index = pack_index;
            break;
        }
    }
    if soul_pack_index <= 0 {
        return 0;
    }

    let mut ankh_ante = -1i64;
    let mut ecto_ante = -1i64;
    'outer: for a in 1..=4 {
        for _ in 1..8 {
            if ankh_ante > 0 && ecto_ante > 0 {
                break 'outer;
            }
            let shop_item = inst.next_shop_item(a);
            if ankh_ante <= 0 && shop_item.value == Item::Ankh {
                ankh_ante = a as i64;
            } else if ecto_ante <= 0 && shop_item.value == Item::Ectoplasm {
                ecto_ante = a as i64;
            }
        }
    }
    if ankh_ante <= 0 || ecto_ante <= 0 {
        return 0;
    }
    soul_pack_index * 10000 + ankh_ante * 100 + ecto_ante
}

pub fn eval_orbital_test(inst: &mut GameInstance) -> i64 {
    inst.init_locks(2, false, true);
    i64::from(inst.next_tag(2) == Item::OrbitalTag && inst.next_orbital_tag() == Item::Straight)
}

pub fn eval_perkeo_observatory(inst: &mut GameInstance) -> i64 {
    inst.init_locks(1, false, false);
    if inst.next_voucher(1) == Item::Telescope {
        inst.activate_voucher(Item::Telescope);
        if inst.next_voucher(2) != Item::Observatory {
            return 0;
        }
    } else {
        return 0;
    }

    for ante in [1, 1, 2, 2, 2] {
        let Some(pack) = inst.next_pack(ante).pack_info() else {
            continue;
        };
        let cards = match pack.pack_type {
            Item::ArcanaPack => inst.arcana_pack(pack.size, ante),
            Item::SpectralPack => inst.spectral_pack(pack.size, ante),
            _ => continue,
        };
        for c in cards {
            if c == Item::TheSoul && inst.next_joker(RngSource::Soul, ante) == Item::Perkeo {
                return 1;
            }
        }
    }
    0
}

pub fn eval_purchaseless(inst: &mut GameInstance) -> i64 {
    let mut passed_filters = 0i64;
    inst.init_locks(2, false, true);
    if inst.next_tag(2) != Item::TopUpTag {
        return passed_filters;
    }
    passed_filters += 1;

    let jkrt1 = inst.next_joker(RngSource::TopUp, 2);
    inst.lock(jkrt1);
    let jkrt2 = inst.next_joker(RngSource::TopUp, 2);
    inst.lock(jkrt2);
    if jkrt1 != Item::Superposition && jkrt2 != Item::Superposition {
        return passed_filters;
    }
    passed_filters += 1;

    if inst.next_tarot(RngSource::Superposition, 2, false) != Item::Judgement {
        return passed_filters;
    }
    let mut has_bull = 0i64;
    let mut has_green = 0i64;
    let mut has_fist = 0i64;
    for _ in 0..3 {
        let jkr = inst.next_joker(RngSource::Judgement, 2);
        inst.lock(jkr);
        if jkr == Item::Bull {
            has_bull = 1;
        }
        if jkr == Item::GreenJoker {
            has_green = 1;
        }
        if jkr == Item::RaisedFist {
            has_fist = 1;
        }
    }
    if has_bull + has_green + has_fist == 3 {
        999
    } else {
        900 + has_bull + has_green + has_fist
    }
}

pub fn eval_red_poly_glass(inst: &mut GameInstance) -> i64 {
    let mut num_cards = 0usize;
    let pack1 = inst.next_pack(1).pack_info().unwrap();
    let pack2 = inst.next_pack(1).pack_info().unwrap();
    if pack1.pack_type == Item::StandardPack {
        num_cards = pack1.size;
    }
    if pack2.pack_type == Item::StandardPack && pack2.size > num_cards {
        num_cards = pack2.size;
    }
    if num_cards == 0 {
        return 0;
    }
    for _ in 0..num_cards {
        let card = inst.standard_card(1);
        if card.enhancement == Item::GlassCard
            && card.edition == Item::Polychrome
            && card.seal == Item::RedSeal
        {
            return 1;
        }
    }
    0
}

pub fn eval_showman_double_legendary(inst: &mut GameInstance) -> i64 {
    let ante = 1;
    inst.params.showman = true;
    if inst.next_tag(1) != Item::CouponTag {
        return 0;
    }
    if inst.next_shop_item(ante).value != Item::Showman
        && inst.next_shop_item(ante).value != Item::Showman
    {
        return 0;
    }
    for _ in 0..2 {
        let Some(pack) = inst.next_pack(1).pack_info() else {
            continue;
        };
        if pack.choices != 2 {
            continue;
        }
        let cards = match pack.pack_type {
            Item::ArcanaPack => inst.arcana_pack(pack.size, 1),
            Item::SpectralPack => inst.spectral_pack(pack.size, 1),
            _ => continue,
        };
        let score = cards.into_iter().filter(|&c| c == Item::TheSoul).count() as i64;
        if score >= 2 {
            return score;
        }
    }
    0
}

pub fn eval_showman_emperor_fool(inst: &mut GameInstance) -> i64 {
    let mut best_ante = 0i64;
    let mut best_score = 0i64;
    let mut has_showman_ante = 0i64;
    let mut has_emperor_ante = 0i64;
    let mut has_showman = false;
    let mut max_packs = 4;

    for ante in 1..=5 {
        let mut has_emperor = false;
        for _ in 0..6 {
            let shop_item = inst.next_shop_item(ante);
            if !has_showman && shop_item.value == Item::Showman {
                has_showman = true;
                has_showman_ante = ante as i64;
            }
            if !has_emperor && shop_item.value == Item::TheEmperor {
                has_emperor = true;
                has_emperor_ante = ante as i64;
            }
        }
        if !has_showman {
            for _ in 0..max_packs {
                if let Some(pack) = inst.next_pack(ante).pack_info() {
                    if pack.pack_type == Item::BuffoonPack
                        && inst.buffoon_pack(pack.size, 1).contains(&Item::Showman)
                    {
                        has_showman = true;
                        has_showman_ante = ante as i64;
                    }
                }
            }
        }
        max_packs = 6;

        if !has_emperor {
            continue;
        }

        let mut score = 0i64;
        loop {
            let first = inst.next_tarot(RngSource::Emperor, ante, false);
            let second = inst.next_tarot(RngSource::Emperor, ante, false);
            let chained = |t: Item| t == Item::TheFool || (has_showman && t == Item::TheEmperor);
            if chained(first) || chained(second) {
                score += 1;
            } else {
                break;
            }
        }
        if score >= best_score {
            best_ante = ante as i64;
            best_score = score;
        }
    }

    if best_score < 5 {
        return 0;
    }
    best_score * 1_000_000 + has_showman_ante * 10_000 + has_emperor_ante * 100 + best_ante
}

pub fn eval_speedrun(inst: &mut GameInstance) -> i64 {
    inst.init_locks(1, false, true);
    let mut found_bull = false;
    for _ in 0..2 {
        if inst.next_shop_item(2).value == Item::Bull {
            found_bull = true;
        }
    }
    if !found_bull {
        return 0;
    }

    let mut cash = 4i64;
    let mut doubles = 0i64;
    let mut skips = 0i64;
    let ante_reqs: [i64; 8] = [0, 54, 103, 152, 207, 280, 372, 445];

    while skips < 16 {
        if skips == 2 {
            inst.init_unlocks(2, false);
            cash -= 6;
        }
        let tag = inst.next_tag((1 + skips / 2) as i32);
        if matches!(
            tag,
            Item::StandardTag
                | Item::CharmTag
                | Item::MeteorTag
                | Item::BuffoonTag
                | Item::EtherealTag
        ) {
            return skips;
        }
        if tag == Item::DoubleTag {
            doubles += 1;
        } else {
            doubles = 0;
        }
        if tag == Item::SpeedTag {
            for _ in 0..=doubles {
                cash += 5 * (skips + 1);
            }
            doubles = 0;
        }
        if tag == Item::EconomyTag {
            for _ in 0..=doubles {
                if cash < 40 {
                    cash *= 2;
                } else {
                    cash += 40;
                }
            }
        }
        skips += 1;
        if skips % 2 == 0 {
            if cash < ante_reqs[(skips / 2 - 1) as usize] {
                return skips;
            }
            if skips != 16 {
                cash += 12;
                if skips > 2 {
                    cash += 1;
                }
            }
        }
    }
    cash
}

pub fn eval_speedrun_skipless(inst: &mut GameInstance) -> i64 {
    let mut passed_filters = 0i64;
    let jkr1 = inst.shop_joker(1);
    let jkr2 = inst.shop_joker(1);
    if jkr1 == Item::Stuntman || jkr2 == Item::Stuntman {
        passed_filters += 1;
    } else {
        return passed_filters;
    }

    let jkr1 = inst.shop_joker(1);
    let jkr2 = inst.shop_joker(1);
    if jkr1 == Item::Rocket
        || jkr2 == Item::Rocket
        || jkr1 == Item::ToTheMoon
        || jkr2 == Item::ToTheMoon
    {
        passed_filters += 1;
    } else {
        return passed_filters;
    }

    inst.shop_joker(5);
    inst.shop_joker(5);
    let jkr1 = inst.shop_joker(5);
    let jkr2 = inst.shop_joker(5);
    if jkr1 == Item::Bull || jkr2 == Item::Bull {
        999
    } else {
        passed_filters
    }
}

pub fn eval_straight_flushes(inst: &mut GameInstance) -> i64 {
    inst.set_deck(Item::RedDeck);
    let mut score = 0i64;
    for _ in 0..2 {
        let hand = inst.next_hand_drawn(1);
        if !has_straight_flush(&hand) {
            break;
        }
        score += 1;
    }
    score
}

fn has_straight_flush(hand: &[Item]) -> bool {
    for &card in hand {
        let c_rank = card.rank();
        if matches!(c_rank, Item::Jack | Item::Queen | Item::King) {
            continue;
        }
        let c_suit = card.suit();
        let mut target_rank = c_rank;
        let mut ok = true;
        for _ in 1..5 {
            target_rank = target_rank.next_rank();
            let target_card = Item::from_rank_suit(target_rank, c_suit);
            if !hand.contains(&target_card) {
                ok = false;
                break;
            }
        }
        if ok {
            return true;
        }
    }
    false
}
