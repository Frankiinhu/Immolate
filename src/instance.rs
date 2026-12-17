//! Core Balatro seed simulation engine (`GameInstance`),
//! ported 1:1 from `lib/instance.cl`, `lib/functions.cl`, and `lib/immolate.cl`.

use crate::cache::{NodeKey, NodeSegment, RandomType, RngCache, RngNode, RngSource};
use crate::items::{
    common_jokers, rare_jokers, uncommon_jokers, vouchers, Card, Item, ItemType, JokerData,
    JokerStickers, Pack, Rarity, ShopInstance, ShopItem, WeightedItem, ABANDONED_DECK_ORDER,
    BOSSES, CARDS, CHECKERED_DECK_ORDER, DECK_ORDER_PRE_1_0_0_N, ENHANCEMENTS, ITEMS_COUNT,
    LEGENDARY_JOKERS, PACKS, PACKS_TOTAL_WEIGHT, PLANETS, POKER_HANDS, RANKS, SPECTRALS, SUITS,
    TAGS, TAROTS,
};
use crate::rng::{pseudohash, round_digits, fract, LuaRandom};
use crate::seed::Seed;

/// Balatro game version targeted by the simulator (`VER1..VER4` in `lib/immolate.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameVersion {
    pub v1: u32,
    pub v2: u32,
    pub v3: u32,
    pub v4: u32,
}

impl GameVersion {
    pub const fn new(v1: u32, v2: u32, v3: u32, v4: u32) -> Self {
        Self { v1, v2, v3, v4 }
    }

    /// Default version in `lib/immolate.cl` (`1.0.1f`, where `'f'` = 6).
    pub const fn v1_0_1f() -> Self {
        Self::new(1, 0, 1, 6)
    }

    /// Balatro `1.0.0n` (`'n'` = 14).
    pub const fn v1_0_0n() -> Self {
        Self::new(1, 0, 0, 14)
    }

    /// Balatro demo (`0.9.3n`).
    pub const fn demo() -> Self {
        Self::new(0, 9, 3, 14)
    }

    #[inline]
    pub const fn at_least(self, v1: u32, v2: u32, v3: u32, v4: u32) -> bool {
        (self.v1, self.v2, self.v3, self.v4) >= (v1, v2, v3, v4)
    }

    #[inline]
    pub const fn at_most(self, v1: u32, v2: u32, v3: u32, v4: u32) -> bool {
        (self.v1, self.v2, self.v3, self.v4) <= (v1, v2, v3, v4)
    }

    #[inline]
    pub const fn is_demo(self) -> bool {
        self.at_most(0, 9999, 9999, 9999)
    }
}

impl Default for GameVersion {
    fn default() -> Self {
        Self::v1_0_1f()
    }
}

/// Configuration parameters for a run (`struct InstanceParameters` in `lib/instance.cl`).
#[derive(Debug, Clone)]
pub struct InstanceParams {
    pub deck: Item,
    pub stake: Item,
    pub vouchers: [bool; 32],
    pub showman: bool,
    pub deck_cards: [Item; 52],
    pub deck_size: usize,
    pub hand_size: usize,
}

impl Default for InstanceParams {
    fn default() -> Self {
        Self {
            deck: Item::RedDeck,
            stake: Item::WhiteStake,
            vouchers: [false; 32],
            showman: false,
            deck_cards: [Item::Retry; 52],
            deck_size: 52,
            hand_size: 8,
        }
    }
}

/// Stateful Balatro RNG instance for a single seed (`struct GameInstance` in `lib/instance.cl`).
#[derive(Debug, Clone)]
pub struct GameInstance {
    pub seed: Seed,
    pub rng_cache: RngCache,
    pub hashed_seed: f64,
    pub rng: LuaRandom,
    pub locked: [bool; ITEMS_COUNT],
    pub params: InstanceParams,
    pub version: GameVersion,
}

impl GameInstance {
    /// Creates a new instance for `seed` using the default version (`1.0.1f`).
    pub fn new(seed: Seed) -> Self {
        Self::with_version(seed, GameVersion::default())
    }

    /// Creates a new instance for `seed` targeting a specific Balatro [`GameVersion`].
    pub fn with_version(seed: Seed, version: GameVersion) -> Self {
        let mut locked = [false; ITEMS_COUNT];
        // Matches `instance inst = {.locked = {true}};` in `lib/instance.cl`:
        // index 0 (Retry) is locked so pools containing Retry resample automatically.
        locked[Item::Retry as usize] = true;

        let mut buf = [0u8; 8];
        let bytes = seed.write_bytes(&mut buf);
        let hashed_seed = crate::rng::pseudohash_bytes(bytes);

        Self {
            seed,
            rng_cache: RngCache::new(),
            hashed_seed,
            rng: LuaRandom::default(),
            locked,
            params: InstanceParams::default(),
            version,
        }
    }

    /// Locks an item from being rolled (`lock(Item)`).
    #[inline]
    pub fn lock(&mut self, item: Item) {
        self.locked[item as usize] = true;
    }

    /// Unlocks an item (`unlock(Item)`).
    #[inline]
    pub fn unlock(&mut self, item: Item) {
        self.locked[item as usize] = false;
    }

    /// Checks whether an item is currently locked (`isLocked(Item)`).
    #[inline]
    pub fn is_locked(&self, item: Item) -> bool {
        self.locked[item as usize]
    }

    /// Advances or initializes an RNG cache node (`get_node_child` in `lib/instance.cl`).
    pub fn get_node_child(&mut self, segments: &[NodeSegment]) -> f64 {
        let key = NodeKey::new(segments);
        let state = if let Some(node) = self.rng_cache.find_mut(&key) {
            node.rng_state = round_digits(fract(node.rng_state * 1.72431234 + 2.134453429141), 13);
            node.rng_state
        } else {
            let mut ph_str = key.format_prefix();
            let mut buf = [0u8; 8];
            let seed_bytes = self.seed.write_bytes(&mut buf);
            // SAFETY: SEED_CHARS are ASCII.
            ph_str.push_str(unsafe { std::str::from_utf8_unchecked(seed_bytes) });
            let initial = pseudohash(&ph_str);
            let next_state = round_digits(fract(initial * 1.72431234 + 2.134453429141), 13);
            self.rng_cache.nodes.push(RngNode {
                key,
                rng_state: next_state,
            });
            next_state
        };
        (state + self.hashed_seed) / 2.0
    }

    /// Generates a uniform random float in `[0.0, 1.0)` for a node key (`random` in `lib/instance.cl`).
    pub fn random(&mut self, segments: &[NodeSegment]) -> f64 {
        if !segments.is_empty() {
            let child = self.get_node_child(segments);
            self.rng = LuaRandom::from_seed(child);
        }
        self.rng.random()
    }

    /// Generates a random float from a single [`RandomType`] (`random_simple`).
    #[inline]
    pub fn random_simple(&mut self, rt: RandomType) -> f64 {
        self.random(&[NodeSegment::Type(rt)])
    }

    /// Generates a uniform integer in `[min, max]` inclusive (`randint`).
    pub fn randint(&mut self, segments: &[NodeSegment], min: u64, max: u64) -> u64 {
        if !segments.is_empty() {
            let child = self.get_node_child(segments);
            self.rng = LuaRandom::from_seed(child);
        }
        self.rng.randint(min, max)
    }

    /// Picks a random item from `items` (`randchoice`).
    pub fn randchoice(&mut self, segments: &[NodeSegment], items: &[Item]) -> Item {
        if !segments.is_empty() {
            let child = self.get_node_child(segments);
            self.rng = LuaRandom::from_seed(child);
        }
        let idx = self.rng.randint(1, items.len() as u64) as usize;
        items[idx - 1]
    }

    /// Picks a random item with locked-item resampling (`randchoice_common`).
    pub fn randchoice_common(
        &mut self,
        rng_type: RandomType,
        src: RngSource,
        ante: i32,
        items: &[Item],
    ) -> Item {
        let mut item = self.randchoice(
            &[
                NodeSegment::Type(rng_type),
                NodeSegment::Source(src),
                NodeSegment::Ante(ante),
            ],
            items,
        );
        if !self.params.showman && self.is_locked(item) {
            let mut resample_num = 1;
            while self.is_locked(item) {
                item = self.randchoice(
                    &[
                        NodeSegment::Type(rng_type),
                        NodeSegment::Source(src),
                        NodeSegment::Ante(ante),
                        NodeSegment::Resample(resample_num),
                    ],
                    items,
                );
                resample_num += 1;
            }
        }
        item
    }

    /// Samples from a specific resample queue (`randchoice_resample`).
    pub fn randchoice_resample(
        &mut self,
        rng_type: RandomType,
        src: RngSource,
        ante: i32,
        items: &[Item],
        resample_num: i32,
    ) -> Item {
        self.randchoice(
            &[
                NodeSegment::Type(rng_type),
                NodeSegment::Source(src),
                NodeSegment::Ante(ante),
                NodeSegment::Resample(resample_num),
            ],
            items,
        )
    }

    /// Picks a random item using a single [`RandomType`] (`randchoice_simple`).
    #[inline]
    pub fn randchoice_simple(&mut self, rng_type: RandomType, items: &[Item]) -> Item {
        self.randchoice(&[NodeSegment::Type(rng_type)], items)
    }

    /// Generates `size` unique (unless Showman is active) items (`randlist`).
    pub fn randlist(
        &mut self,
        size: usize,
        rng_type: RandomType,
        src: RngSource,
        ante: i32,
        items: &[Item],
    ) -> Vec<Item> {
        let mut out = Vec::with_capacity(size);
        for _ in 0..size {
            let picked = self.randchoice_common(rng_type, src, ante, items);
            out.push(picked);
            if !self.params.showman {
                self.lock(picked);
            }
        }
        if !self.params.showman {
            for &picked in &out {
                self.unlock(picked);
            }
        }
        out
    }

    /// Picks a weighted random item (`randweightedchoice`).
    pub fn randweightedchoice(
        &mut self,
        segments: &[NodeSegment],
        items: &[WeightedItem],
        total_weight: f64,
    ) -> Item {
        let poll = self.random(segments) * total_weight;
        let mut idx = 0usize;
        let mut weight = 0.0f64;
        while weight < poll && idx < items.len() {
            weight += items[idx].weight;
            idx += 1;
        }
        items[idx.saturating_sub(1)].item
    }

    /// Locks items according to ante, profile state, and run start (`init_locks` in `lib/instance.cl`).
    pub fn init_locks(&mut self, ante: i32, fresh_profile: bool, fresh_run: bool) {
        if ante < 2 {
            for item in [
                Item::TheMouth,
                Item::TheFish,
                Item::TheWall,
                Item::TheHouse,
                Item::TheMark,
                Item::TheWheel,
                Item::TheArm,
                Item::TheWater,
                Item::TheNeedle,
                Item::TheFlint,
                Item::NegativeTag,
                Item::StandardTag,
                Item::MeteorTag,
                Item::BuffoonTag,
                Item::HandyTag,
                Item::GarbageTag,
                Item::EtherealTag,
                Item::TopUpTag,
                Item::OrbitalTag,
            ] {
                self.lock(item);
            }
        }
        if ante < 3 {
            self.lock(Item::TheTooth);
            self.lock(Item::TheEye);
        }
        if ante < 4 {
            self.lock(Item::ThePlant);
        }
        if ante < 5 {
            self.lock(Item::TheSerpent);
        }
        if ante < 6 {
            self.lock(Item::TheOx);
        }

        if fresh_profile {
            for item in [
                Item::NegativeTag,
                Item::FoilTag,
                Item::HolographicTag,
                Item::PolychromeTag,
                Item::GoldenTicket,
                Item::MrBones,
                Item::Acrobat,
                Item::SockAndBuskin,
                Item::Swashbuckler,
                Item::Troubadour,
                Item::Certificate,
                Item::SmearedJoker,
                Item::Throwback,
                Item::HangingChad,
                Item::RoughGem,
                Item::Bloodstone,
                Item::Arrowhead,
                Item::OnyxAgate,
                Item::GlassJoker,
                Item::Showman,
                Item::FlowerPot,
                Item::Blueprint,
                Item::WeeJoker,
                Item::MerryAndy,
                Item::OopsAll6s,
                Item::TheIdol,
                Item::SeeingDouble,
                Item::Matador,
                Item::HitTheRoad,
                Item::TheDuo,
                Item::TheTrio,
                Item::TheFamily,
                Item::TheOrder,
                Item::TheTribe,
                Item::Stuntman,
                Item::InvisibleJoker,
                Item::Brainstorm,
                Item::Satellite,
                Item::ShootTheMoon,
                Item::DriversLicense,
                Item::Cartomancer,
                Item::Astronomer,
                Item::BurntJoker,
                Item::Bootstraps,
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
                self.lock(item);
            }
        }

        if fresh_run {
            for item in [
                Item::PlanetX,
                Item::Ceres,
                Item::Eris,
                Item::FiveOfAKind,
                Item::FlushHouse,
                Item::FlushFive,
                Item::StoneJoker,
                Item::SteelJoker,
                Item::GlassJoker,
                Item::GoldenTicket,
                Item::LuckyCat,
                Item::Cavendish,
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
                self.lock(item);
            }
        }
    }

    /// Unlocks ante-gated bosses and tags when entering `ante` (`init_unlocks` in `lib/instance.cl`).
    pub fn init_unlocks(&mut self, ante: i32, fresh_profile: bool) {
        if ante == 2 {
            for item in [
                Item::TheMouth,
                Item::TheFish,
                Item::TheWall,
                Item::TheHouse,
                Item::TheMark,
                Item::TheWheel,
                Item::TheArm,
                Item::TheWater,
                Item::TheNeedle,
                Item::TheFlint,
                Item::StandardTag,
                Item::MeteorTag,
                Item::BuffoonTag,
                Item::HandyTag,
                Item::GarbageTag,
                Item::EtherealTag,
                Item::TopUpTag,
                Item::OrbitalTag,
            ] {
                self.unlock(item);
            }
            if !fresh_profile {
                self.unlock(Item::NegativeTag);
            }
        }
        if ante == 3 {
            self.unlock(Item::TheTooth);
            self.unlock(Item::TheEye);
        }
        if ante == 4 {
            self.unlock(Item::ThePlant);
        }
        if ante == 5 {
            self.unlock(Item::TheSerpent);
        }
        if ante == 6 {
            self.unlock(Item::TheOx);
        }
    }

    // ========================================================================
    // Vouchers & Run Configuration (`lib/functions.cl`)
    // ========================================================================

    /// Checks whether a voucher is currently active (`is_voucher_active`).
    #[inline]
    pub fn is_voucher_active(&self, voucher: Item) -> bool {
        voucher
            .voucher_index()
            .map(|idx| self.params.vouchers[idx])
            .unwrap_or(false)
    }

    /// Activates a voucher and adjusts tier-2 voucher locks (`activate_voucher`).
    pub fn activate_voucher(&mut self, voucher: Item) {
        if let Some(voucher_index) = voucher.voucher_index() {
            self.params.vouchers[voucher_index] = true;
            self.lock(voucher);
            if voucher_index % 2 == 1 {
                self.params.vouchers[voucher_index - 1] = true;
            } else {
                self.unlock(vouchers(GameVersion::v1_0_1f())[voucher_index + 1]);
            }
        }
    }

    /// Sets the active deck (`set_deck`), activating Zodiac Deck's vouchers if applicable.
    pub fn set_deck(&mut self, deck: Item) {
        self.params.deck = deck;
        if deck == Item::ZodiacDeck {
            self.activate_voucher(Item::PlanetMerchant);
            self.activate_voucher(Item::TarotMerchant);
        }
    }

    /// Sets the active stake (`set_stake`).
    #[inline]
    pub fn set_stake(&mut self, stake: Item) {
        self.params.stake = stake;
    }

    // ========================================================================
    // Standard Playing Cards (`lib/functions.cl`)
    // ========================================================================

    pub fn standard_enhancement(&mut self, ante: i32) -> Item {
        let roll = if self.version.at_most(1, 0, 0, 10) {
            self.random_simple(RandomType::StandardHasEnhancement)
        } else {
            self.random(&[
                NodeSegment::Type(RandomType::StandardHasEnhancement),
                NodeSegment::Ante(ante),
            ])
        };
        if roll <= 0.6 {
            return Item::NoEnhancement;
        }
        self.randchoice_common(
            RandomType::Enhancement,
            RngSource::Standard,
            ante,
            &ENHANCEMENTS,
        )
    }

    pub fn standard_base(&mut self, ante: i32) -> Item {
        self.randchoice_common(RandomType::Card, RngSource::Standard, ante, &CARDS)
    }

    pub fn standard_edition(&mut self, ante: i32) -> Item {
        let val = if self.version.at_most(0, 9, 3, 14) {
            self.random_simple(RandomType::StandardEdition)
        } else {
            self.random(&[
                NodeSegment::Type(RandomType::StandardEdition),
                NodeSegment::Ante(ante),
            ])
        };
        if val > 0.988 {
            Item::Polychrome
        } else if val > 0.96 {
            Item::Holographic
        } else if val > 0.92 {
            Item::Foil
        } else {
            Item::NoEdition
        }
    }

    pub fn standard_seal(&mut self, ante: i32) -> Item {
        let (has_seal, val) = if self.version.at_most(1, 0, 0, 10) {
            let hs = self.random_simple(RandomType::StandardHasSeal);
            if hs <= 0.8 {
                return Item::NoSeal;
            }
            (hs, self.random_simple(RandomType::StandardSeal))
        } else {
            let hs = self.random(&[
                NodeSegment::Type(RandomType::StandardHasSeal),
                NodeSegment::Ante(ante),
            ]);
            if hs <= 0.8 {
                return Item::NoSeal;
            }
            (
                hs,
                self.random(&[
                    NodeSegment::Type(RandomType::StandardSeal),
                    NodeSegment::Ante(ante),
                ]),
            )
        };
        let _ = has_seal;
        if val > 0.75 {
            Item::RedSeal
        } else if val > 0.5 {
            Item::BlueSeal
        } else if val > 0.25 {
            Item::GoldSeal
        } else {
            Item::PurpleSeal
        }
    }

    pub fn standard_card(&mut self, ante: i32) -> Card {
        Card {
            enhancement: self.standard_enhancement(ante),
            base: self.standard_base(ante),
            edition: self.standard_edition(ante),
            seal: self.standard_seal(ante),
        }
    }

    // ========================================================================
    // Packs & Consumables (`lib/functions.cl`)
    // ========================================================================

    pub fn next_pack(&mut self, ante: i32) -> Item {
        if self.version.is_demo() {
            if self.version.at_most(0, 9, 3, 12) {
                self.randweightedchoice(
                    &[NodeSegment::Type(RandomType::ShopPack)],
                    &PACKS,
                    PACKS_TOTAL_WEIGHT,
                )
            } else {
                self.randweightedchoice(
                    &[
                        NodeSegment::Type(RandomType::ShopPack),
                        NodeSegment::Ante(ante),
                    ],
                    &PACKS,
                    PACKS_TOTAL_WEIGHT,
                )
            }
        } else if self.version.at_most(1, 0, 0, 2) {
            self.randweightedchoice(
                &[NodeSegment::Type(RandomType::ShopPack)],
                &PACKS,
                PACKS_TOTAL_WEIGHT,
            )
        } else if self.version.at_most(1, 0, 0, 99) {
            self.randweightedchoice(
                &[
                    NodeSegment::Type(RandomType::ShopPack),
                    NodeSegment::Ante(ante),
                ],
                &PACKS,
                PACKS_TOTAL_WEIGHT,
            )
        } else {
            if ante <= 2 && !self.rng_cache.generated_first_pack {
                self.rng_cache.generated_first_pack = true;
                return Item::BuffoonPack;
            }
            self.randweightedchoice(
                &[
                    NodeSegment::Type(RandomType::ShopPack),
                    NodeSegment::Ante(ante),
                ],
                &PACKS,
                PACKS_TOTAL_WEIGHT,
            )
        }
    }

    pub fn next_tarot(&mut self, source: RngSource, ante: i32, soulable: bool) -> Item {
        if !self.version.is_demo() && soulable && (self.params.showman || !self.is_locked(Item::TheSoul)) {
            let roll = if self.version.at_most(1, 0, 0, 10) {
                self.random(&[
                    NodeSegment::Type(RandomType::Soul),
                    NodeSegment::Type(RandomType::Tarot),
                ])
            } else {
                self.random(&[
                    NodeSegment::Type(RandomType::Soul),
                    NodeSegment::Type(RandomType::Tarot),
                    NodeSegment::Ante(ante),
                ])
            };
            if roll > 0.997 {
                return Item::TheSoul;
            }
        }
        self.randchoice_common(RandomType::Tarot, source, ante, &TAROTS)
    }

    pub fn next_planet(&mut self, source: RngSource, ante: i32, soulable: bool) -> Item {
        if !self.version.is_demo() && soulable && (self.params.showman || !self.is_locked(Item::BlackHole)) {
            let roll = if self.version.at_most(1, 0, 0, 10) {
                self.random(&[
                    NodeSegment::Type(RandomType::Soul),
                    NodeSegment::Type(RandomType::Planet),
                ])
            } else {
                self.random(&[
                    NodeSegment::Type(RandomType::Soul),
                    NodeSegment::Type(RandomType::Planet),
                    NodeSegment::Ante(ante),
                ])
            };
            if roll > 0.997 {
                return Item::BlackHole;
            }
        }
        self.randchoice_common(RandomType::Planet, source, ante, &PLANETS)
    }

    pub fn next_spectral(&mut self, source: RngSource, ante: i32, soulable: bool) -> Item {
        if !self.version.is_demo() && soulable {
            let mut forced_key = Item::Retry;
            let use_old = self.version.at_most(1, 0, 0, 10);
            if self.params.showman || !self.is_locked(Item::TheSoul) {
                let roll = if use_old {
                    self.random(&[
                        NodeSegment::Type(RandomType::Soul),
                        NodeSegment::Type(RandomType::Spectral),
                    ])
                } else {
                    self.random(&[
                        NodeSegment::Type(RandomType::Soul),
                        NodeSegment::Type(RandomType::Spectral),
                        NodeSegment::Ante(ante),
                    ])
                };
                if roll > 0.997 {
                    forced_key = Item::TheSoul;
                }
            }
            if self.params.showman || !self.is_locked(Item::BlackHole) {
                let roll = if use_old {
                    self.random(&[
                        NodeSegment::Type(RandomType::Soul),
                        NodeSegment::Type(RandomType::Spectral),
                    ])
                } else {
                    self.random(&[
                        NodeSegment::Type(RandomType::Soul),
                        NodeSegment::Type(RandomType::Spectral),
                        NodeSegment::Ante(ante),
                    ])
                };
                if roll > 0.997 {
                    forced_key = Item::BlackHole;
                }
            }
            if forced_key != Item::Retry {
                return forced_key;
            }
        }
        self.randchoice_common(RandomType::Spectral, source, ante, &SPECTRALS)
    }

    // ========================================================================
    // Jokers (`lib/functions.cl`)
    // ========================================================================

    pub fn next_joker_rarity(&mut self, source: RngSource, ante: i32) -> Rarity {
        match source {
            RngSource::Soul => Rarity::Legendary,
            RngSource::Wraith | RngSource::RareTag => Rarity::Rare,
            RngSource::UncommonTag => Rarity::Uncommon,
            RngSource::RiffRaff => Rarity::Common,
            _ => {
                let random_number = self.random(&[
                    NodeSegment::Type(RandomType::JokerRarity),
                    NodeSegment::Ante(ante),
                    NodeSegment::Source(source),
                ]);
                if random_number > 0.95 {
                    Rarity::Rare
                } else if random_number > 0.7 {
                    Rarity::Uncommon
                } else {
                    Rarity::Common
                }
            }
        }
    }

    pub fn next_joker_edition(&mut self, source: RngSource, ante: i32) -> Item {
        let poll = self.random(&[
            NodeSegment::Type(RandomType::JokerEdition),
            NodeSegment::Source(source),
            NodeSegment::Ante(ante),
        ]);
        if poll > 0.997 {
            Item::Negative
        } else if poll > 0.994 {
            Item::Polychrome
        } else if poll > 0.98 {
            Item::Holographic
        } else if poll > 0.96 {
            Item::Foil
        } else {
            Item::NoEdition
        }
    }

    pub fn next_joker_with_info(&mut self, source: RngSource, ante: i32) -> JokerData {
        let next_rarity = self.next_joker_rarity(source, ante);
        let next_joker = self.roll_joker_for_rarity(next_rarity, source, ante);

        let mut stickers = JokerStickers::default();
        if source == RngSource::Shop || source == RngSource::Buffoon {
            let sticker_poll = self.random(&[
                NodeSegment::Type(if source == RngSource::Buffoon {
                    RandomType::EternalPerishablePack
                } else {
                    RandomType::EternalPerishable
                }),
                NodeSegment::Ante(ante),
            ]);
            if self.params.stake >= Item::BlackStake && sticker_poll > 0.7 && can_be_eternal(next_joker) {
                stickers.eternal = true;
            }
            if self.params.stake >= Item::OrangeStake
                && sticker_poll > 0.4
                && sticker_poll <= 0.7
                && can_be_perishable(next_joker)
            {
                stickers.perishable = true;
            }
            if self.params.stake >= Item::GoldStake {
                stickers.rental = self.random(&[
                    NodeSegment::Type(if source == RngSource::Buffoon {
                        RandomType::RentalPack
                    } else {
                        RandomType::Rental
                    }),
                    NodeSegment::Ante(ante),
                ]) > 0.7;
            }
        }

        JokerData {
            joker: next_joker,
            rarity: next_rarity,
            edition: self.next_joker_edition(source, ante),
            stickers,
        }
    }

    pub fn next_joker(&mut self, source: RngSource, ante: i32) -> Item {
        let next_rarity = self.next_joker_rarity(source, ante);
        self.roll_joker_for_rarity(next_rarity, source, ante)
    }

    fn roll_joker_for_rarity(&mut self, rarity: Rarity, source: RngSource, ante: i32) -> Item {
        match rarity {
            Rarity::Legendary => {
                if self.version.at_most(1, 0, 0, 99) {
                    self.randchoice_common(
                        RandomType::JokerLegendary,
                        source,
                        ante,
                        &LEGENDARY_JOKERS,
                    )
                } else {
                    self.randchoice_simple(RandomType::JokerLegendary, &LEGENDARY_JOKERS)
                }
            }
            Rarity::Rare => self.randchoice_common(
                RandomType::JokerRare,
                source,
                ante,
                rare_jokers(self.version),
            ),
            Rarity::Uncommon => self.randchoice_common(
                RandomType::JokerUncommon,
                source,
                ante,
                uncommon_jokers(self.version),
            ),
            Rarity::Common => self.randchoice_common(
                RandomType::JokerCommon,
                source,
                ante,
                common_jokers(self.version),
            ),
        }
    }

    // ========================================================================
    // Shop (`lib/functions.cl`)
    // ========================================================================

    pub fn get_shop_instance(&self) -> ShopInstance {
        let tarot_rate = if self.is_voucher_active(Item::TarotTycoon) {
            32.0
        } else if self.is_voucher_active(Item::TarotMerchant) {
            9.6
        } else {
            4.0
        };
        let planet_rate = if self.is_voucher_active(Item::PlanetTycoon) {
            32.0
        } else if self.is_voucher_active(Item::PlanetMerchant) {
            9.6
        } else {
            4.0
        };
        let playing_card_rate = if self.is_voucher_active(Item::MagicTrick) {
            4.0
        } else {
            0.0
        };
        let spectral_rate = if self.params.deck == Item::GhostDeck {
            2.0
        } else {
            0.0
        };

        ShopInstance {
            joker_rate: 20.0,
            tarot_rate,
            planet_rate,
            playing_card_rate,
            spectral_rate,
        }
    }

    pub fn next_shop_item(&mut self, ante: i32) -> ShopItem {
        let shop_instance = self.get_shop_instance();
        let card_type = self.random(&[
            NodeSegment::Type(RandomType::CardType),
            NodeSegment::Ante(ante),
        ]) * shop_instance.total_rate();
        let item_type = shop_instance.item_type(card_type);
        let mut shop_joker = JokerData::default();
        let value = match item_type {
            ItemType::Joker => {
                shop_joker = self.next_joker_with_info(RngSource::Shop, ante);
                shop_joker.joker
            }
            ItemType::Tarot => self.next_tarot(RngSource::Shop, ante, false),
            ItemType::Planet => self.next_planet(RngSource::Shop, ante, false),
            ItemType::Spectral => self.next_spectral(RngSource::Shop, ante, false),
            ItemType::PlayingCard => Item::Retry,
        };
        ShopItem {
            item_type,
            value,
            joker: shop_joker,
        }
    }

    pub fn shop_joker(&mut self, ante: i32) -> Item {
        let card_type = self.random(&[
            NodeSegment::Type(RandomType::CardType),
            NodeSegment::Ante(ante),
        ]) * 28.0;
        if card_type <= 20.0 {
            self.next_joker(RngSource::Shop, ante)
        } else {
            Item::Retry
        }
    }

    pub fn shop_tarot(&mut self, ante: i32) -> Item {
        let card_type = self.random(&[
            NodeSegment::Type(RandomType::CardType),
            NodeSegment::Ante(ante),
        ]) * 28.0;
        if card_type > 20.0 && card_type <= 24.0 {
            self.next_tarot(RngSource::Shop, ante, false)
        } else {
            Item::Retry
        }
    }

    pub fn shop_planet(&mut self, ante: i32) -> Item {
        let card_type = self.random(&[
            NodeSegment::Type(RandomType::CardType),
            NodeSegment::Ante(ante),
        ]) * 28.0;
        if card_type > 24.0 {
            self.next_planet(RngSource::Shop, ante, false)
        } else {
            Item::Retry
        }
    }

    // ========================================================================
    // Tags, Booster Pack Contents, Vouchers, Bosses (`lib/functions.cl`)
    // ========================================================================

    pub fn next_tag(&mut self, ante: i32) -> Item {
        self.randchoice_common(RandomType::Tags, RngSource::Null, ante, &TAGS)
    }

    pub fn arcana_pack(&mut self, size: usize, ante: i32) -> Vec<Item> {
        if self.version.is_demo() {
            return self.randlist(size, RandomType::Tarot, RngSource::Arcana, ante, &TAROTS);
        }
        let mut out = Vec::with_capacity(size);
        for _ in 0..size {
            let item = self.next_tarot(RngSource::Arcana, ante, true);
            out.push(item);
            if !self.params.showman {
                self.lock(item);
            }
        }
        for &item in &out {
            self.unlock(item);
        }
        out
    }

    pub fn celestial_pack(&mut self, size: usize, ante: i32) -> Vec<Item> {
        if self.version.is_demo() {
            return self.randlist(size, RandomType::Planet, RngSource::Celestial, ante, &PLANETS);
        }
        let mut out = Vec::with_capacity(size);
        for _ in 0..size {
            let item = self.next_planet(RngSource::Celestial, ante, true);
            out.push(item);
            if !self.params.showman {
                self.lock(item);
            }
        }
        for &item in &out {
            self.unlock(item);
        }
        out
    }

    pub fn spectral_pack(&mut self, size: usize, ante: i32) -> Vec<Item> {
        if self.version.is_demo() {
            return self.randlist(
                size,
                RandomType::Spectral,
                RngSource::Spectral,
                ante,
                &SPECTRALS,
            );
        }
        let mut out = Vec::with_capacity(size);
        for _ in 0..size {
            let item = self.next_spectral(RngSource::Spectral, ante, true);
            out.push(item);
            if !self.params.showman {
                self.lock(item);
            }
        }
        for &item in &out {
            self.unlock(item);
        }
        out
    }

    pub fn buffoon_pack(&mut self, size: usize, ante: i32) -> Vec<Item> {
        let mut out = Vec::with_capacity(size);
        for _ in 0..size {
            let item = self.next_joker(RngSource::Buffoon, ante);
            out.push(item);
            if !self.params.showman {
                self.lock(item);
            }
        }
        for &item in &out {
            self.unlock(item);
        }
        out
    }

    pub fn buffoon_pack_detailed(&mut self, size: usize, ante: i32) -> Vec<JokerData> {
        let mut out = Vec::with_capacity(size);
        for _ in 0..size {
            let data = self.next_joker_with_info(RngSource::Buffoon, ante);
            out.push(data);
            if !self.params.showman {
                self.lock(data.joker);
            }
        }
        for data in &out {
            self.unlock(data.joker);
        }
        out
    }

    pub fn buffoon_pack_editions(&mut self, size: usize, ante: i32) -> Vec<Item> {
        (0..size)
            .map(|_| self.next_joker_edition(RngSource::Buffoon, ante))
            .collect()
    }

    pub fn standard_pack(&mut self, size: usize, ante: i32) -> Vec<Card> {
        (0..size).map(|_| self.standard_card(ante)).collect()
    }

    // ========================================================================
    // Specific RNG Events (`lib/functions.cl`)
    // ========================================================================

    pub fn misprint(&mut self) -> i32 {
        let max = if self.version.is_demo() { 20 } else { 23 };
        self.randint(&[NodeSegment::Type(RandomType::Misprint)], 0, max) as i32
    }

    pub fn lucky_mult(&mut self) -> bool {
        self.random_simple(RandomType::LuckyMult) < 1.0 / 5.0
    }

    pub fn lucky_money(&mut self) -> bool {
        self.random_simple(RandomType::LuckyMoney) < 1.0 / 15.0
    }

    pub fn sigil_suit(&mut self) -> Item {
        self.randchoice_simple(RandomType::Sigil, &SUITS)
    }

    pub fn ouija_rank(&mut self) -> Item {
        self.randchoice_simple(RandomType::Ouija, &RANKS)
    }

    pub fn wheel_of_fortune_edition(&mut self) -> Item {
        let odds = if self.version.at_most(0, 9, 3, 12) {
            1.0 / 5.0
        } else {
            1.0 / 4.0
        };
        if self.random_simple(RandomType::WheelOfFortune) < odds {
            self.random_simple(RandomType::WheelOfFortune);
            let poll = self.random_simple(RandomType::WheelOfFortune);
            if poll > 0.85 {
                Item::Polychrome
            } else if poll > 0.5 {
                Item::Holographic
            } else {
                Item::Foil
            }
        } else {
            Item::NoEdition
        }
    }

    pub fn gros_michel_extinct(&mut self) -> bool {
        let odds = if self.version.is_demo() {
            1.0 / 15.0
        } else if self.version.at_most(1, 0, 0, 99) {
            1.0 / 4.0
        } else {
            1.0 / 6.0
        };
        self.random_simple(RandomType::GrosMichel) < odds
    }

    pub fn cavendish_extinct(&mut self) -> bool {
        self.random_simple(RandomType::Cavendish) < 1.0 / 1000.0
    }

    pub fn next_voucher(&mut self, ante: i32) -> Item {
        let pool = vouchers(self.version);
        let mut item = self.randchoice(
            &[
                NodeSegment::Type(RandomType::Voucher),
                NodeSegment::Ante(ante),
            ],
            pool,
        );
        if self.is_locked(item) {
            let mut resample_num = 1;
            while self.is_locked(item) {
                item = self.randchoice(
                    &[
                        NodeSegment::Type(RandomType::Voucher),
                        NodeSegment::Ante(ante),
                        NodeSegment::Resample(resample_num),
                    ],
                    pool,
                );
                resample_num += 1;
            }
        }
        item
    }

    pub fn next_voucher_from_tag(&mut self, _ante: i32) -> Item {
        let pool = vouchers(self.version);
        let mut item = self.randchoice_simple(RandomType::VoucherTag, pool);
        if self.is_locked(item) {
            let mut resample_num = 1;
            while self.is_locked(item) {
                item = self.randchoice(
                    &[
                        NodeSegment::Type(RandomType::VoucherTag),
                        NodeSegment::Resample(resample_num),
                    ],
                    pool,
                );
                resample_num += 1;
            }
        }
        item
    }

    pub fn next_boss(&mut self, ante: i32) -> Item {
        let finisher = ante % 8 == 0;
        let mut boss_pool = Vec::with_capacity(28);
        for &boss in &BOSSES {
            if !self.is_locked(boss) && (boss.is_finisher_boss() == finisher) {
                boss_pool.push(boss);
            }
        }
        if boss_pool.is_empty() {
            for &boss in &BOSSES {
                if boss.is_finisher_boss() == finisher {
                    self.unlock(boss);
                    boss_pool.push(boss);
                }
            }
        }
        let child = self.get_node_child(&[NodeSegment::Type(RandomType::Boss)]);
        self.rng = LuaRandom::from_seed(child);
        let idx = self.rng.randint(0, (boss_pool.len() - 1) as u64) as usize;
        let chosen = boss_pool[idx];
        self.lock(chosen);
        chosen
    }

    // ========================================================================
    // Deck Shuffling & Orbital Tag (`lib/functions.cl`)
    // ========================================================================

    pub fn init_erratic_deck(&mut self) {
        for i in 0..52 {
            self.params.deck_cards[i] = self.randchoice_simple(RandomType::Erratic, &CARDS);
        }
        self.params.deck_cards[..self.params.deck_size].sort();
    }

    pub fn init_deck(&mut self) -> Vec<Item> {
        if self.params.deck_cards[0] == Item::Retry {
            match self.params.deck {
                Item::ErraticDeck => {
                    self.params.deck_size = 52;
                    self.init_erratic_deck();
                }
                Item::AbandonedDeck => {
                    self.params.deck_cards[..40].copy_from_slice(&ABANDONED_DECK_ORDER);
                    self.params.deck_size = 40;
                }
                Item::CheckeredDeck => {
                    self.params.deck_cards[..52].copy_from_slice(&CHECKERED_DECK_ORDER);
                    self.params.deck_size = 52;
                }
                _ => {
                    if self.version.at_most(1, 0, 0, 13) {
                        self.params.deck_cards[..52].copy_from_slice(&DECK_ORDER_PRE_1_0_0_N);
                    } else {
                        self.params.deck_cards[..52].copy_from_slice(&CARDS);
                    }
                    self.params.deck_size = 52;
                }
            }
            if self.params.deck == Item::PaintedDeck {
                self.params.hand_size = 10;
            }
        }
        self.params.deck_cards[..self.params.deck_size].to_vec()
    }

    pub fn shuffle_deck(&mut self, ante: i32) -> Vec<Item> {
        let mut deck = self.init_deck();
        let child = self.get_node_child(&[
            NodeSegment::Type(RandomType::ShuffleNewRound),
            NodeSegment::Ante(ante),
        ]);
        self.rng = LuaRandom::from_seed(child);
        for i in (1..self.params.deck_size).rev() {
            let x = (self.rng.randint(1, (i + 1) as u64) - 1) as usize;
            deck.swap(i, x);
        }
        deck
    }

    pub fn next_hand_drawn(&mut self, ante: i32) -> Vec<Item> {
        let deck = self.shuffle_deck(ante);
        let deck_size = self.params.deck_size;
        let hand_size = self.params.hand_size;
        (0..hand_size)
            .map(|i| deck[deck_size - (hand_size - i)])
            .collect()
    }

    pub fn next_orbital_tag(&mut self) -> Item {
        let unlocked_hands: Vec<Item> = POKER_HANDS
            .iter()
            .copied()
            .filter(|&hand| !self.is_locked(hand))
            .collect();
        self.randchoice_simple(RandomType::OrbitalTag, &unlocked_hands)
    }
}

#[inline]
fn can_be_eternal(joker: Item) -> bool {
    !matches!(
        joker,
        Item::GrosMichel
            | Item::IceCream
            | Item::Cavendish
            | Item::Luchador
            | Item::TurtleBean
            | Item::DietCola
            | Item::Popcorn
            | Item::Ramen
            | Item::Seltzer
            | Item::MrBones
            | Item::InvisibleJoker
    )
}

#[inline]
fn can_be_perishable(joker: Item) -> bool {
    !matches!(
        joker,
        Item::CeremonialDagger
            | Item::RideTheBus
            | Item::Runner
            | Item::Constellation
            | Item::GreenJoker
            | Item::RedCard
            | Item::Madness
            | Item::SquareJoker
            | Item::Vampire
            | Item::Rocket
            | Item::Obelisk
            | Item::LuckyCat
            | Item::FlashCard
            | Item::SpareTrousers
            | Item::Castle
            | Item::WeeJoker
    )
}
