//! RNG cache types and node key strings, ported 1:1 from `lib/cache.cl`.

/// RNG stream type (`enum RandomType` / `rtype` in `lib/cache.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum RandomType {
    JokerCommon = 0,
    JokerUncommon,
    JokerRare,
    JokerLegendary,
    JokerRarity,
    JokerEdition,
    Misprint,
    StandardHasEnhancement,
    Enhancement,
    Card,
    StandardEdition,
    StandardHasSeal,
    StandardSeal,
    ShopPack,
    Tarot,
    Spectral,
    Tags,
    ShuffleNewRound,
    CardType,
    Planet,
    LuckyMult,
    LuckyMoney,
    Sigil,
    Ouija,
    WheelOfFortune,
    GrosMichel,
    Cavendish,
    Voucher,
    VoucherTag,
    OrbitalTag,
    Soul,
    Erratic,
    Eternal,
    Perishable,
    EternalPerishable,
    EternalPerishablePack,
    Rental,
    RentalPack,
    Boss,
}

impl RandomType {
    /// Balatro node prefix string (`type_str` in `lib/cache.cl`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::JokerCommon => "Joker1",
            Self::JokerUncommon => "Joker2",
            Self::JokerRare => "Joker3",
            Self::JokerLegendary => "Joker4",
            Self::JokerRarity => "rarity",
            Self::JokerEdition => "edi",
            Self::Misprint => "misprint",
            Self::StandardHasEnhancement => "stdset",
            Self::Enhancement => "Enhanced",
            Self::Card => "front",
            Self::StandardEdition => "standard_edition",
            Self::StandardHasSeal => "stdseal",
            Self::StandardSeal => "stdsealtype",
            Self::ShopPack => "shop_pack",
            Self::Tarot => "Tarot",
            Self::Spectral => "Spectral",
            Self::Tags => "Tag",
            Self::ShuffleNewRound => "nr",
            Self::CardType => "cdt",
            Self::Planet => "Planet",
            Self::LuckyMult => "lucky_mult",
            Self::LuckyMoney => "lucky_money",
            Self::Sigil => "sigil",
            Self::Ouija => "ouija",
            Self::WheelOfFortune => "wheel_of_fortune",
            Self::GrosMichel => "gros_michel",
            Self::Cavendish => "cavendish",
            Self::Voucher => "Voucher",
            Self::VoucherTag => "Voucher_fromtag",
            Self::OrbitalTag => "orbital",
            Self::Soul => "soul_",
            Self::Erratic => "erratic",
            Self::Eternal => "stake_shop_joker_eternal",
            Self::Perishable => "ssjp",
            Self::EternalPerishable => "etperpoll",
            Self::EternalPerishablePack => "packetper",
            Self::Rental => "ssjr",
            Self::RentalPack => "packssjr",
            Self::Boss => "boss",
        }
    }
}

/// Source generating an item (`enum RNGSource` / `rsrc` in `lib/cache.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum RngSource {
    Shop = 0,
    Emperor,
    HighPriestess,
    Judgement,
    Wraith,
    Arcana,
    Celestial,
    Spectral,
    Standard,
    Buffoon,
    Vagabond,
    Superposition,
    Seance,
    SixthSense,
    TopUp,
    RareTag,
    UncommonTag,
    BlueSeal,
    PurpleSeal,
    EightBall,
    Soul,
    RiffRaff,
    Cartomancer,
    Null,
}

impl RngSource {
    /// Balatro node source string (`source_str` in `lib/cache.cl`).
    ///
    /// Note: `PurpleSeal` intentionally maps to `"8ba"` matching Balatro and `lib/cache.cl`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Shop => "sho",
            Self::Emperor => "emp",
            Self::HighPriestess => "pri",
            Self::Judgement => "jud",
            Self::Wraith => "wra",
            Self::Arcana => "ar1",
            Self::Celestial => "pl1",
            Self::Spectral => "spe",
            Self::Standard => "sta",
            Self::Buffoon => "buf",
            Self::Vagabond => "vag",
            Self::Superposition => "sup",
            Self::Seance => "sea",
            Self::SixthSense => "sixth",
            Self::TopUp => "top",
            Self::RareTag => "rta",
            Self::UncommonTag => "uta",
            Self::BlueSeal => "blusl",
            Self::PurpleSeal => "8ba",
            Self::EightBall => "8ba",
            Self::Soul => "sou",
            Self::RiffRaff => "rif",
            Self::Cartomancer => "car",
            Self::Null => "",
        }
    }

    /// Human-readable display name (matching `print_source` in `filters/perkeo_analyzer.cl`).
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Shop => "Shop",
            Self::Emperor => "Emperor",
            Self::HighPriestess => "High Priestess",
            Self::Judgement => "Judgement",
            Self::Wraith => "Wraith",
            Self::Arcana => "Arcana",
            Self::Celestial => "Celestial",
            Self::Spectral => "Spectral",
            Self::Standard => "Standard",
            Self::Buffoon => "Buffoon",
            Self::Vagabond => "Vagabond",
            Self::Superposition => "Superposition",
            Self::Seance => "Seance",
            Self::SixthSense => "Sixth Sense",
            Self::TopUp => "Top-up",
            Self::RareTag => "Rare Tag",
            Self::UncommonTag => "Uncommon Tag",
            Self::BlueSeal => "Blue Seal",
            Self::PurpleSeal => "Purple Seal",
            Self::EightBall => "8 Ball",
            Self::Soul => "Soul",
            Self::RiffRaff => "Riff-raff",
            Self::Cartomancer => "Cartomancer",
            Self::Null => "null",
        }
    }
}

/// Key segment for an RNG cache node (`enum NodeType` / `ntype` in `lib/cache.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeSegment {
    Type(RandomType),
    Source(RngSource),
    Ante(i32),
    Resample(i32),
}

impl NodeSegment {
    pub fn write_to(&self, out: &mut String) {
        use std::fmt::Write;
        match *self {
            Self::Type(rt) => out.push_str(rt.as_str()),
            Self::Source(src) => out.push_str(src.as_str()),
            Self::Ante(a) => {
                let _ = write!(out, "{a}");
            }
            Self::Resample(r) => {
                if r != 0 {
                    let _ = write!(out, "_resample{}", r + 1);
                }
            }
        }
    }
}

/// Key identifying a cached RNG stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeKey {
    pub segments: [NodeSegment; 4],
    pub depth: usize,
}

impl NodeKey {
    pub fn new(segments: &[NodeSegment]) -> Self {
        debug_assert!(!segments.is_empty() && segments.len() <= 4);
        let mut arr = [NodeSegment::Ante(0); 4];
        let len = segments.len().min(4);
        arr[..len].copy_from_slice(&segments[..len]);
        Self {
            segments: arr,
            depth: len,
        }
    }

    pub fn format_prefix(&self) -> String {
        let mut s = String::with_capacity(32);
        for seg in &self.segments[..self.depth] {
            seg.write_to(&mut s);
        }
        s
    }
}

/// Entry stored inside [`RngCache`].
#[derive(Debug, Clone)]
pub struct RngNode {
    pub key: NodeKey,
    pub rng_state: f64,
}

/// Per-instance RNG state cache (`struct Cache` in `lib/cache.cl`).
#[derive(Debug, Clone, Default)]
pub struct RngCache {
    pub nodes: Vec<RngNode>,
    pub generated_first_pack: bool,
}

impl RngCache {
    pub fn new() -> Self {
        Self {
            nodes: Vec::with_capacity(64),
            generated_first_pack: false,
        }
    }

    pub fn find_mut(&mut self, key: &NodeKey) -> Option<&mut RngNode> {
        self.nodes.iter_mut().find(|n| &n.key == key)
    }
}
