use immolate::prelude::*;
use immolate::{
    list_cl_filters, pseudohash, pseudohash_legacy, search_cpu, CpuSearchConfig, LuaRandom,
    TOTAL_SEEDS,
};

#[test]
fn seed_roundtrip_and_skip() {
    let empty = Seed::empty();
    assert_eq!(empty.tell(), 0);
    assert_eq!(empty.to_string(), "");

    let mut s = Seed::empty();
    assert!(s.skip(1));
    assert_eq!(s.to_string(), "1");
    assert_eq!(s.tell(), 1);

    let mut z = Seed::new("Z").unwrap();
    assert_eq!(z.tell(), 35);
    assert!(z.next());
    assert_eq!(z.to_string(), "11");
    assert_eq!(z.tell(), 36);

    let mut a = Seed::new("11").unwrap();
    assert!(a.skip(35));
    assert_eq!(a.to_string(), "21");
    assert_eq!(a.tell(), 71);

    let mut max = Seed::from_index(TOTAL_SEEDS - 1).unwrap();
    assert_eq!(max.to_string(), "ZZZZZZZZ");
    assert!(!max.next());

    assert!(Seed::new("123456789").is_err());
    assert!(Seed::new("0").is_err()); // '0' is not a valid Balatro seed char
    assert!(Seed::new("abc").is_err());
}

#[test]
fn seed_c8_interop() {
    let seed = Seed::new("ALEEB").unwrap();
    let c8 = seed.to_c8();
    assert_eq!(c8, [b'A' as i8, b'L' as i8, b'E' as i8, b'E' as i8, b'B' as i8, 0, 0, 0]);
    let back = Seed::from_c8(c8).unwrap();
    assert_eq!(back, seed);
}

#[test]
fn rng_determinism() {
    let h1 = pseudohash("ALEEB");
    let h2 = pseudohash("ALEEB");
    assert_eq!(h1, h2);
    assert!((0.0..=1.0).contains(&h1));

    let hl = pseudohash_legacy("ALEEB");
    assert!((0.0..=1.0).contains(&hl));

    let mut lr1 = LuaRandom::from_seed(h1);
    let mut lr2 = LuaRandom::from_seed(h1);
    for _ in 0..16 {
        assert_eq!(lr1.random(), lr2.random());
    }
    let val = lr1.randint(1, 52);
    assert!((1..=52).contains(&val));
}

#[test]
fn item_helpers_and_parsing() {
    assert_eq!(Item::Ace.next_rank(), Item::Rank2);
    assert_eq!(Item::Rank2.next_rank(), Item::Rank3);
    assert_eq!(Item::from_rank_suit(Item::Ace, Item::Spades), Item::SA);
    assert_eq!(Item::SA.suit(), Item::Spades);
    assert_eq!(Item::SA.rank(), Item::Ace);
    assert_eq!(Item::from_rank_suit(Item::Rank10, Item::Hearts), Item::HT);
    assert_eq!(Item::HT.suit(), Item::Hearts);
    assert_eq!(Item::HT.rank(), Item::Rank10);

    let pack = Item::MegaArcanaPack.pack_info().unwrap();
    assert_eq!(pack.pack_type, Item::ArcanaPack);
    assert_eq!(pack.size, 5);
    assert_eq!(pack.choices, 2);

    assert_eq!(Item::parse_deck("ghost").unwrap(), Item::GhostDeck);
    assert_eq!(Item::parse_stake("Gold Stake").unwrap(), Item::GoldStake);
    assert_eq!("Oops! All 6s".parse::<Item>().unwrap(), Item::OopsAll6s);
}

#[test]
fn game_instance_simulation_smoke() {
    let seed = Seed::new("ALEEB").unwrap();
    let mut inst = GameInstance::new(seed);
    inst.set_deck(Item::GhostDeck);
    inst.set_stake(Item::GoldStake);
    inst.init_locks(1, false, true);

    assert!(inst.is_voucher_active(Item::TarotMerchant) == false);
    inst.activate_voucher(Item::Telescope);
    assert!(inst.is_voucher_active(Item::Telescope));
    assert!(!inst.is_locked(Item::Observatory));

    let boss = inst.next_boss(1);
    assert!(boss.is_regular_boss());
    let finisher = inst.next_boss(8);
    assert!(finisher.is_finisher_boss());

    // First pack in 1.0.1f Ante <= 2 is always Buffoon Pack
    assert_eq!(inst.next_pack(1), Item::BuffoonPack);

    let shop_item = inst.next_shop_item(1);
    assert_ne!(shop_item.value, Item::Retry);

    let hand = inst.next_hand_drawn(1);
    assert_eq!(hand.len(), 8);
}

#[test]
fn analyzer_and_cpu_search() {
    let seed = Seed::new("ALEEB").unwrap();
    let analysis = analyze_seed(seed, &AnalyzerConfig::default());
    assert_eq!(analysis.antes.len(), 8);
    let rendered = analysis.to_string();
    assert!(rendered.contains("==ANTE 1=="));

    let queues = analyze_consumable_queues(seed, &PerkeoAnalyzerConfig::default());
    assert_eq!(queues.antes.len(), 8);

    let cfg = CpuSearchConfig {
        starting_seed: Seed::new("1").unwrap(),
        num_seeds: 25,
        cutoff: 1,
        fixed_cutoff: true,
        threads: 2,
        version: GameVersion::default(),
        print_matches: false,
    };
    let res = search_cpu(&BuiltinFilter::ErraticFlushFive, &cfg).unwrap();
    assert_eq!(res.seeds_searched, 25);
    assert!(!res.matches.is_empty());
}

#[test]
fn cl_filters_discovered() {
    let filters = list_cl_filters(None).unwrap();
    assert!(filters.contains(&"analyzer".to_string()));
    assert!(filters.contains(&"erratic_flush_five".to_string()));
}
