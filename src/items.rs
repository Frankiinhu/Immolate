//! All Balatro items, pools, structs, and card/pack helpers,
//! ported 1:1 from `lib/items.cl` and `lib/debug.cl`.

use std::fmt;
use std::str::FromStr;

use crate::error::{ImmolateError, Result};
use crate::instance::GameVersion;

/// Every item, card, deck, blind, tag, voucher, stake, and challenge in Immolate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(usize)]
pub enum Item {
    Retry = 0,

    // Common Jokers (61)
    Joker,
    GreedyJoker,
    LustyJoker,
    WrathfulJoker,
    GluttonousJoker,
    JollyJoker,
    ZanyJoker,
    MadJoker,
    CrazyJoker,
    DrollJoker,
    SlyJoker,
    WilyJoker,
    CleverJoker,
    DeviousJoker,
    CraftyJoker,
    HalfJoker,
    CreditCard,
    Banner,
    MysticSummit,
    EightBall,
    Misprint,
    RaisedFist,
    ChaosTheClown,
    ScaryFace,
    AbstractJoker,
    DelayedGratification,
    GrosMichel,
    EvenSteven,
    OddTodd,
    Scholar,
    BusinessCard,
    Supernova,
    RideTheBus,
    Egg,
    Runner,
    IceCream,
    Splash,
    BlueJoker,
    FacelessJoker,
    GreenJoker,
    Superposition,
    ToDoList,
    Cavendish,
    RedCard,
    SquareJoker,
    RiffRaff,
    Photograph,
    ReservedParking,
    MailInRebate,
    Hallucination,
    FortuneTeller,
    Juggler,
    Drunkard,
    GoldenJoker,
    Popcorn,
    WalkieTalkie,
    SmileyFace,
    GoldenTicket,
    Swashbuckler,
    HangingChad,
    ShootTheMoon,

    // Uncommon Jokers (64)
    JokerStencil,
    FourFingers,
    Mime,
    CeremonialDagger,
    MarbleJoker,
    LoyaltyCard,
    Dusk,
    Fibonacci,
    SteelJoker,
    Hack,
    Pareidolia,
    SpaceJoker,
    Burglar,
    Blackboard,
    SixthSense,
    Constellation,
    Hiker,
    CardSharp,
    Madness,
    Seance,
    Shortcut,
    Hologram,
    Cloud9,
    Rocket,
    MidasMask,
    Luchador,
    GiftCard,
    TurtleBean,
    Erosion,
    ToTheMoon,
    StoneJoker,
    LuckyCat,
    Bull,
    DietCola,
    TradingCard,
    FlashCard,
    SpareTrousers,
    Ramen,
    Seltzer,
    Castle,
    MrBones,
    Acrobat,
    SockAndBuskin,
    Troubadour,
    Certificate,
    SmearedJoker,
    Throwback,
    RoughGem,
    Bloodstone,
    Arrowhead,
    OnyxAgate,
    GlassJoker,
    Showman,
    FlowerPot,
    MerryAndy,
    OopsAll6s,
    TheIdol,
    SeeingDouble,
    Matador,
    Stuntman,
    Satellite,
    Cartomancer,
    Astronomer,
    Bootstraps,

    // Rare Jokers (20)
    DNA,
    Vampire,
    Vagabond,
    Baron,
    Obelisk,
    BaseballCard,
    AncientJoker,
    Campfire,
    Blueprint,
    WeeJoker,
    HitTheRoad,
    TheDuo,
    TheTrio,
    TheFamily,
    TheOrder,
    TheTribe,
    InvisibleJoker,
    Brainstorm,
    DriversLicense,
    BurntJoker,

    // Legendary Jokers (5)
    Canio,
    Triboulet,
    Yorick,
    Chicot,
    Perkeo,

    // Vouchers (32)
    Overstock,
    OverstockPlus,
    ClearanceSale,
    Liquidation,
    Hone,
    GlowUp,
    RerollSurplus,
    RerollGlut,
    CrystalBall,
    OmenGlobe,
    Telescope,
    Observatory,
    Grabber,
    NachoTong,
    Wasteful,
    Recyclomancy,
    TarotMerchant,
    TarotTycoon,
    PlanetMerchant,
    PlanetTycoon,
    SeedMoney,
    MoneyTree,
    Blank,
    Antimatter,
    MagicTrick,
    Illusion,
    Hieroglyph,
    Petroglyph,
    DirectorsCut,
    Retcon,
    PaintBrush,
    Palette,

    // Tarots (22)
    TheFool,
    TheMagician,
    TheHighPriestess,
    TheEmpress,
    TheEmperor,
    TheHierophant,
    TheLovers,
    TheChariot,
    Justice,
    TheHermit,
    TheWheelOfFortune,
    Strength,
    TheHangedMan,
    Death,
    Temperance,
    TheDevil,
    TheTower,
    TheStar,
    TheMoon,
    TheSun,
    Judgement,
    TheWorld,

    // Planets (12)
    Mercury,
    Venus,
    Earth,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
    Pluto,
    PlanetX,
    Ceres,
    Eris,

    // Poker Hands (12)
    Pair,
    ThreeOfAKind,
    FullHouse,
    FourOfAKind,
    Flush,
    Straight,
    TwoPair,
    StraightFlush,
    HighCard,
    FiveOfAKind,
    FlushHouse,
    FlushFive,

    // Spectrals (18)
    Familiar,
    Grim,
    Incantation,
    Talisman,
    Aura,
    Wraith,
    Sigil,
    Ouija,
    Ectoplasm,
    Immolate,
    Ankh,
    DejaVu,
    Hex,
    Trance,
    Medium,
    Cryptid,
    TheSoul,
    BlackHole,

    // Enhancements (9)
    NoEnhancement,
    BonusCard,
    MultCard,
    WildCard,
    GlassCard,
    SteelCard,
    StoneCard,
    GoldCard,
    LuckyCard,

    // Seals (5)
    NoSeal,
    GoldSeal,
    RedSeal,
    BlueSeal,
    PurpleSeal,

    // Editions (5)
    NoEdition,
    Foil,
    Holographic,
    Polychrome,
    Negative,

    // Booster Packs (15)
    ArcanaPack,
    JumboArcanaPack,
    MegaArcanaPack,
    CelestialPack,
    JumboCelestialPack,
    MegaCelestialPack,
    StandardPack,
    JumboStandardPack,
    MegaStandardPack,
    BuffoonPack,
    JumboBuffoonPack,
    MegaBuffoonPack,
    SpectralPack,
    JumboSpectralPack,
    MegaSpectralPack,

    // Tags (24)
    UncommonTag,
    RareTag,
    NegativeTag,
    FoilTag,
    HolographicTag,
    PolychromeTag,
    InvestmentTag,
    VoucherTag,
    BossTag,
    StandardTag,
    CharmTag,
    MeteorTag,
    BuffoonTag,
    HandyTag,
    GarbageTag,
    EtherealTag,
    CouponTag,
    DoubleTag,
    JuggleTag,
    D6Tag,
    TopUpTag,
    SpeedTag,
    OrbitalTag,
    EconomyTag,

    // Blinds (30: 2 regular + 23 normal bosses + 5 finisher bosses)
    SmallBlind,
    BigBlind,
    TheHook,
    TheOx,
    TheHouse,
    TheWall,
    TheWheel,
    TheArm,
    TheClub,
    TheFish,
    ThePsychic,
    TheGoad,
    TheWater,
    TheWindow,
    TheManacle,
    TheEye,
    TheMouth,
    ThePlant,
    TheSerpent,
    ThePillar,
    TheNeedle,
    TheHead,
    TheTooth,
    TheFlint,
    TheMark,
    AmberAcorn,
    VerdantLeaf,
    VioletVessel,
    CrimsonHeart,
    CeruleanBell,

    // Suits (4)
    Hearts,
    Clubs,
    Diamonds,
    Spades,

    // Ranks (13)
    Rank2,
    Rank3,
    Rank4,
    Rank5,
    Rank6,
    Rank7,
    Rank8,
    Rank9,
    Rank10,
    Jack,
    Queen,
    King,
    Ace,

    // Cards (52) — exact OpenCL order: 2..9, A, J, K, Q, T per suit
    C2,
    C3,
    C4,
    C5,
    C6,
    C7,
    C8,
    C9,
    CA,
    CJ,
    CK,
    CQ,
    CT,
    D2,
    D3,
    D4,
    D5,
    D6,
    D7,
    D8,
    D9,
    DA,
    DJ,
    DK,
    DQ,
    DT,
    H2,
    H3,
    H4,
    H5,
    H6,
    H7,
    H8,
    H9,
    HA,
    HJ,
    HK,
    HQ,
    HT,
    S2,
    S3,
    S4,
    S5,
    S6,
    S7,
    S8,
    S9,
    SA,
    SJ,
    SK,
    SQ,
    ST,

    // Decks (16)
    RedDeck,
    BlueDeck,
    YellowDeck,
    GreenDeck,
    BlackDeck,
    MagicDeck,
    NebulaDeck,
    GhostDeck,
    AbandonedDeck,
    CheckeredDeck,
    ZodiacDeck,
    PaintedDeck,
    AnaglyphDeck,
    PlasmaDeck,
    ErraticDeck,
    ChallengeDeck,

    // Challenges (20)
    TheOmelette,
    FifteenMinuteCity,
    RichGetRicher,
    OnAKnifesEdge,
    XRayVision,
    MadWorld,
    LuxuryTax,
    NonPerishable,
    Medusa,
    DoubleOrNothing,
    Typecast,
    Inflation,
    BramPoker,
    Fragile,
    Monolith,
    BlastOff,
    FiveCardDraw,
    GoldenNeedle,
    Cruelty,
    Jokerless,

    // Stakes (8)
    WhiteStake,
    RedStake,
    GreenStake,
    BlackStake,
    BlueStake,
    PurpleStake,
    OrangeStake,
    GoldStake,
}

/// Total number of [`Item`] variants (`ITEMS_END` equivalent).
pub const ITEMS_COUNT: usize = (Item::GoldStake as usize) + 1;

impl Item {
    /// Converts a card (`C2..=ST`) into its suit (`Clubs`, `Diamonds`, `Hearts`, `Spades`).
    #[inline]
    pub fn suit(self) -> Self {
        let v = self as usize;
        if v <= Self::CT as usize {
            Self::Clubs
        } else if v <= Self::DT as usize {
            Self::Diamonds
        } else if v <= Self::HT as usize {
            Self::Hearts
        } else {
            Self::Spades
        }
    }

    /// Converts a card (`C2..=ST`) into its rank (`Rank2..=Ace`).
    #[inline]
    pub fn rank(self) -> Self {
        let offset = ((self as usize) - (Self::C2 as usize)) % 13;
        match offset {
            0 => Self::Rank2,
            1 => Self::Rank3,
            2 => Self::Rank4,
            3 => Self::Rank5,
            4 => Self::Rank6,
            5 => Self::Rank7,
            6 => Self::Rank8,
            7 => Self::Rank9,
            8 => Self::Ace,
            9 => Self::Jack,
            10 => Self::King,
            11 => Self::Queen,
            _ => Self::Rank10,
        }
    }

    /// Returns the next rank (`next_rank` in `lib/items.cl`; `Ace -> Rank2`).
    #[inline]
    pub fn next_rank(self) -> Self {
        match self {
            Self::Rank2 => Self::Rank3,
            Self::Rank3 => Self::Rank4,
            Self::Rank4 => Self::Rank5,
            Self::Rank5 => Self::Rank6,
            Self::Rank6 => Self::Rank7,
            Self::Rank7 => Self::Rank8,
            Self::Rank8 => Self::Rank9,
            Self::Rank9 => Self::Rank10,
            Self::Rank10 => Self::Jack,
            Self::Jack => Self::Queen,
            Self::Queen => Self::King,
            Self::King => Self::Ace,
            Self::Ace => Self::Rank2,
            other => other,
        }
    }

    /// Base card for a suit (`suit_repr` in `lib/items.cl`).
    #[inline]
    pub fn suit_repr(self) -> Self {
        match self {
            Self::Clubs => Self::C2,
            Self::Diamonds => Self::D2,
            Self::Hearts => Self::H2,
            _ => Self::S2,
        }
    }

    /// Base club card for a rank (`rank_repr` in `lib/items.cl`).
    #[inline]
    pub fn rank_repr(self) -> Self {
        match self {
            Self::Rank2 => Self::C2,
            Self::Rank3 => Self::C3,
            Self::Rank4 => Self::C4,
            Self::Rank5 => Self::C5,
            Self::Rank6 => Self::C6,
            Self::Rank7 => Self::C7,
            Self::Rank8 => Self::C8,
            Self::Rank9 => Self::C9,
            Self::Rank10 => Self::CT,
            Self::Jack => Self::CJ,
            Self::Queen => Self::CQ,
            Self::King => Self::CK,
            _ => Self::CA,
        }
    }

    /// Combines a rank (`Rank2..=Ace`) and suit (`Hearts..=Spades`) into a card (`C2..=ST`).
    #[inline]
    pub fn from_rank_suit(rank: Self, suit: Self) -> Self {
        let suit_base = suit.suit_repr() as usize;
        let rank_offset = (rank.rank_repr() as usize) - (Self::C2 as usize);
        CARDS[rank_offset + (suit_base - (Self::C2 as usize))]
    }

    /// Returns booster pack metadata (`pack_info` in `lib/items.cl`).
    #[inline]
    pub fn pack_info(self) -> Option<Pack> {
        let start = Self::ArcanaPack as usize;
        let end = Self::MegaSpectralPack as usize;
        let idx = self as usize;
        if idx >= start && idx <= end {
            Some(PACK_INFO[idx - start])
        } else {
            None
        }
    }

    /// `0..32` voucher index if this item is a voucher, `None` otherwise.
    #[inline]
    pub fn voucher_index(self) -> Option<usize> {
        let start = Self::Overstock as usize;
        let end = Self::Palette as usize;
        let idx = self as usize;
        if idx >= start && idx <= end {
            Some(idx - start)
        } else {
            None
        }
    }

    /// `0..52` card index if this item is a playing card (`C2..=ST`).
    #[inline]
    pub fn card_index(self) -> Option<usize> {
        let start = Self::C2 as usize;
        let end = Self::ST as usize;
        let idx = self as usize;
        if idx >= start && idx <= end {
            Some(idx - start)
        } else {
            None
        }
    }

    /// `0..13` rank index if this item is a rank (`Rank2..=Ace`).
    #[inline]
    pub fn rank_index(self) -> Option<usize> {
        let start = Self::Rank2 as usize;
        let end = Self::Ace as usize;
        let idx = self as usize;
        if idx >= start && idx <= end {
            Some(idx - start)
        } else {
            None
        }
    }

    /// Returns `true` for finisher boss blinds (Ante 8/16/...).
    #[inline]
    pub fn is_finisher_boss(self) -> bool {
        let idx = self as usize;
        idx >= Self::AmberAcorn as usize && idx <= Self::CeruleanBell as usize
    }

    /// Returns `true` for non-finisher boss blinds.
    #[inline]
    pub fn is_regular_boss(self) -> bool {
        let idx = self as usize;
        idx >= Self::TheHook as usize && idx <= Self::TheMark as usize
    }

    /// Returns `true` for any joker.
    #[inline]
    pub fn is_joker(self) -> bool {
        let idx = self as usize;
        idx >= Self::Joker as usize && idx <= Self::Perkeo as usize
    }

    /// Returns `true` for any voucher.
    #[inline]
    pub fn is_voucher(self) -> bool {
        self.voucher_index().is_some()
    }

    /// Returns `true` for any tarot card.
    #[inline]
    pub fn is_tarot(self) -> bool {
        let idx = self as usize;
        idx >= Self::TheFool as usize && idx <= Self::TheWorld as usize
    }

    /// Returns `true` for any planet card.
    #[inline]
    pub fn is_planet(self) -> bool {
        let idx = self as usize;
        idx >= Self::Mercury as usize && idx <= Self::Eris as usize
    }

    /// Returns `true` for any spectral card.
    #[inline]
    pub fn is_spectral(self) -> bool {
        let idx = self as usize;
        idx >= Self::Familiar as usize && idx <= Self::BlackHole as usize
    }

    /// Returns `true` for any deck.
    #[inline]
    pub fn is_deck(self) -> bool {
        let idx = self as usize;
        idx >= Self::RedDeck as usize && idx <= Self::ChallengeDeck as usize
    }

    /// Returns `true` for any stake.
    #[inline]
    pub fn is_stake(self) -> bool {
        let idx = self as usize;
        idx >= Self::WhiteStake as usize && idx <= Self::GoldStake as usize
    }

    /// Human-readable display name matching `print_item` in `lib/debug.cl`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Retry => "RETRY",
            Self::Joker => "Joker",
            Self::GreedyJoker => "Greedy Joker",
            Self::LustyJoker => "Lusty Joker",
            Self::WrathfulJoker => "Wrathful Joker",
            Self::GluttonousJoker => "Gluttonous Joker",
            Self::JollyJoker => "Jolly Joker",
            Self::ZanyJoker => "Zany Joker",
            Self::MadJoker => "Mad Joker",
            Self::CrazyJoker => "Crazy Joker",
            Self::DrollJoker => "Droll Joker",
            Self::SlyJoker => "Sly Joker",
            Self::WilyJoker => "Wily Joker",
            Self::CleverJoker => "Clever Joker",
            Self::DeviousJoker => "Devious Joker",
            Self::CraftyJoker => "Crafty Joker",
            Self::HalfJoker => "Half Joker",
            Self::CreditCard => "Credit Card",
            Self::Banner => "Banner",
            Self::MysticSummit => "Mystic Summit",
            Self::EightBall => "8 Ball",
            Self::Misprint => "Misprint",
            Self::RaisedFist => "Raised Fist",
            Self::ChaosTheClown => "Chaos the Clown",
            Self::ScaryFace => "Scary Face",
            Self::AbstractJoker => "Abstract Joker",
            Self::DelayedGratification => "Delayed Gratification",
            Self::GrosMichel => "Gros Michel",
            Self::EvenSteven => "Even Steven",
            Self::OddTodd => "Odd Todd",
            Self::Scholar => "Scholar",
            Self::BusinessCard => "Business Card",
            Self::Supernova => "Supernova",
            Self::RideTheBus => "Ride the Bus",
            Self::Egg => "Egg",
            Self::Runner => "Runner",
            Self::IceCream => "Ice Cream",
            Self::Splash => "Splash",
            Self::BlueJoker => "Blue Joker",
            Self::FacelessJoker => "Faceless Joker",
            Self::GreenJoker => "Green Joker",
            Self::Superposition => "Superposition",
            Self::ToDoList => "To Do List",
            Self::Cavendish => "Cavendish",
            Self::RedCard => "Red Card",
            Self::SquareJoker => "Square Joker",
            Self::RiffRaff => "Riff-raff",
            Self::Photograph => "Photograph",
            Self::ReservedParking => "Reserved Parking",
            Self::MailInRebate => "Mail-In Rebate",
            Self::Hallucination => "Hallucination",
            Self::FortuneTeller => "Fortune Teller",
            Self::Juggler => "Juggler",
            Self::Drunkard => "Drunkard",
            Self::GoldenJoker => "Golden Joker",
            Self::Popcorn => "Popcorn",
            Self::WalkieTalkie => "Walkie Talkie",
            Self::SmileyFace => "Smiley Face",
            Self::GoldenTicket => "Golden Ticket",
            Self::Swashbuckler => "Swashbuckler",
            Self::HangingChad => "Hanging Chad",
            Self::ShootTheMoon => "Shoot the Moon",
            Self::JokerStencil => "Joker Stencil",
            Self::FourFingers => "Four Fingers",
            Self::Mime => "Mime",
            Self::CeremonialDagger => "Ceremonial Dagger",
            Self::MarbleJoker => "Marble Joker",
            Self::LoyaltyCard => "Loyalty Card",
            Self::Dusk => "Dusk",
            Self::Fibonacci => "Fibonacci",
            Self::SteelJoker => "Steel Joker",
            Self::Hack => "Hack",
            Self::Pareidolia => "Pareidolia",
            Self::SpaceJoker => "Space Joker",
            Self::Burglar => "Burglar",
            Self::Blackboard => "Blackboard",
            Self::SixthSense => "Sixth Sense",
            Self::Constellation => "Constellation",
            Self::Hiker => "Hiker",
            Self::CardSharp => "Card Sharp",
            Self::Madness => "Madness",
            Self::Seance => "Seance",
            Self::Shortcut => "Shortcut",
            Self::Hologram => "Hologram",
            Self::Cloud9 => "Cloud 9",
            Self::Rocket => "Rocket",
            Self::MidasMask => "Midas Mask",
            Self::Luchador => "Luchador",
            Self::GiftCard => "Gift Card",
            Self::TurtleBean => "Turtle Bean",
            Self::Erosion => "Erosion",
            Self::ToTheMoon => "To the Moon",
            Self::StoneJoker => "Stone Joker",
            Self::LuckyCat => "Lucky Cat",
            Self::Bull => "Bull",
            Self::DietCola => "Diet Cola",
            Self::TradingCard => "Trading Card",
            Self::FlashCard => "Flash Card",
            Self::SpareTrousers => "Spare Trousers",
            Self::Ramen => "Ramen",
            Self::Seltzer => "Seltzer",
            Self::Castle => "Castle",
            Self::MrBones => "Mr. Bones",
            Self::Acrobat => "Acrobat",
            Self::SockAndBuskin => "Sock and Buskin",
            Self::Troubadour => "Troubadour",
            Self::Certificate => "Certificate",
            Self::SmearedJoker => "Smeared Joker",
            Self::Throwback => "Throwback",
            Self::RoughGem => "Rough Gem",
            Self::Bloodstone => "Bloodstone",
            Self::Arrowhead => "Arrowhead",
            Self::OnyxAgate => "Onyx Agate",
            Self::GlassJoker => "Glass Joker",
            Self::Showman => "Showman",
            Self::FlowerPot => "Flower Pot",
            Self::MerryAndy => "Merry Andy",
            Self::OopsAll6s => "Oops! All 6s",
            Self::TheIdol => "The Idol",
            Self::SeeingDouble => "Seeing Double",
            Self::Matador => "Matador",
            Self::Stuntman => "Stuntman",
            Self::Satellite => "Satellite",
            Self::Cartomancer => "Cartomancer",
            Self::Astronomer => "Astronomer",
            Self::Bootstraps => "Bootstraps",
            Self::DNA => "DNA",
            Self::Vampire => "Vampire",
            Self::Vagabond => "Vagabond",
            Self::Baron => "Baron",
            Self::Obelisk => "Obelisk",
            Self::BaseballCard => "Baseball Card",
            Self::AncientJoker => "Ancient Joker",
            Self::Campfire => "Campfire",
            Self::Blueprint => "Blueprint",
            Self::WeeJoker => "Wee Joker",
            Self::HitTheRoad => "Hit the Road",
            Self::TheDuo => "The Duo",
            Self::TheTrio => "The Trio",
            Self::TheFamily => "The Family",
            Self::TheOrder => "The Order",
            Self::TheTribe => "The Tribe",
            Self::InvisibleJoker => "Invisible Joker",
            Self::Brainstorm => "Brainstorm",
            Self::DriversLicense => "Driver's License",
            Self::BurntJoker => "Burnt Joker",
            Self::Canio => "Canio",
            Self::Triboulet => "Triboulet",
            Self::Yorick => "Yorick",
            Self::Chicot => "Chicot",
            Self::Perkeo => "Perkeo",
            Self::Overstock => "Overstock",
            Self::OverstockPlus => "Overstock Plus",
            Self::ClearanceSale => "Clearance Sale",
            Self::Liquidation => "Liquidation",
            Self::Hone => "Hone",
            Self::GlowUp => "Glow Up",
            Self::RerollSurplus => "Reroll Surplus",
            Self::RerollGlut => "Reroll Glut",
            Self::CrystalBall => "Crystal Ball",
            Self::OmenGlobe => "Omen Globe",
            Self::Telescope => "Telescope",
            Self::Observatory => "Observatory",
            Self::Grabber => "Grabber",
            Self::NachoTong => "Nacho Tong",
            Self::Wasteful => "Wasteful",
            Self::Recyclomancy => "Recyclomancy",
            Self::TarotMerchant => "Tarot Merchant",
            Self::TarotTycoon => "Tarot Tycoon",
            Self::PlanetMerchant => "Planet Merchant",
            Self::PlanetTycoon => "Planet Tycoon",
            Self::SeedMoney => "Seed Money",
            Self::MoneyTree => "Money Tree",
            Self::Blank => "Blank",
            Self::Antimatter => "Antimatter",
            Self::MagicTrick => "Magic Trick",
            Self::Illusion => "Illusion",
            Self::Hieroglyph => "Hieroglyph",
            Self::Petroglyph => "Petroglyph",
            Self::DirectorsCut => "Director's Cut",
            Self::Retcon => "Retcon",
            Self::PaintBrush => "Paint Brush",
            Self::Palette => "Palette",
            Self::TheFool => "The Fool",
            Self::TheMagician => "The Magician",
            Self::TheHighPriestess => "The High Priestess",
            Self::TheEmpress => "The Empress",
            Self::TheEmperor => "The Emperor",
            Self::TheHierophant => "The Hierophant",
            Self::TheLovers => "The Lovers",
            Self::TheChariot => "The Chariot",
            Self::Justice => "Justice",
            Self::TheHermit => "The Hermit",
            Self::TheWheelOfFortune => "The Wheel of Fortune",
            Self::Strength => "Strength",
            Self::TheHangedMan => "The Hanged Man",
            Self::Death => "Death",
            Self::Temperance => "Temperance",
            Self::TheDevil => "The Devil",
            Self::TheTower => "The Tower",
            Self::TheStar => "The Star",
            Self::TheMoon => "The Moon",
            Self::TheSun => "The Sun",
            Self::Judgement => "Judgement",
            Self::TheWorld => "The World",
            Self::Mercury => "Mercury",
            Self::Venus => "Venus",
            Self::Earth => "Earth",
            Self::Mars => "Mars",
            Self::Jupiter => "Jupiter",
            Self::Saturn => "Saturn",
            Self::Uranus => "Uranus",
            Self::Neptune => "Neptune",
            Self::Pluto => "Pluto",
            Self::PlanetX => "Planet X",
            Self::Ceres => "Ceres",
            Self::Eris => "Eris",
            Self::Pair => "Pair",
            Self::ThreeOfAKind => "Three of a Kind",
            Self::FullHouse => "Full House",
            Self::FourOfAKind => "Four of a Kind",
            Self::Flush => "Flush",
            Self::Straight => "Straight",
            Self::TwoPair => "Two Pair",
            Self::StraightFlush => "Straight Flush",
            Self::HighCard => "High Card",
            Self::FiveOfAKind => "Five of a Kind",
            Self::FlushHouse => "Flush House",
            Self::FlushFive => "Flush Five",
            Self::Familiar => "Familiar",
            Self::Grim => "Grim",
            Self::Incantation => "Incantation",
            Self::Talisman => "Talisman",
            Self::Aura => "Aura",
            Self::Wraith => "Wraith",
            Self::Sigil => "Sigil",
            Self::Ouija => "Ouija",
            Self::Ectoplasm => "Ectoplasm",
            Self::Immolate => "Immolate",
            Self::Ankh => "Ankh",
            Self::DejaVu => "Deja Vu",
            Self::Hex => "Hex",
            Self::Trance => "Trance",
            Self::Medium => "Medium",
            Self::Cryptid => "Cryptid",
            Self::TheSoul => "The Soul",
            Self::BlackHole => "Black Hole",
            Self::NoEnhancement => "No Enhancement",
            Self::BonusCard => "Bonus",
            Self::MultCard => "Mult",
            Self::WildCard => "Wild",
            Self::GlassCard => "Glass",
            Self::SteelCard => "Steel",
            Self::StoneCard => "Stone",
            Self::GoldCard => "Gold",
            Self::LuckyCard => "Lucky",
            Self::NoSeal => "No Seal",
            Self::GoldSeal => "Gold Seal",
            Self::RedSeal => "Red Seal",
            Self::BlueSeal => "Blue Seal",
            Self::PurpleSeal => "Purple Seal",
            Self::NoEdition => "No Edition",
            Self::Foil => "Foil",
            Self::Holographic => "Holographic",
            Self::Polychrome => "Polychrome",
            Self::Negative => "Negative",
            Self::ArcanaPack => "Arcana Pack",
            Self::JumboArcanaPack => "Jumbo Arcana Pack",
            Self::MegaArcanaPack => "Mega Arcana Pack",
            Self::CelestialPack => "Celestial Pack",
            Self::JumboCelestialPack => "Jumbo Celestial Pack",
            Self::MegaCelestialPack => "Mega Celestial Pack",
            Self::StandardPack => "Standard Pack",
            Self::JumboStandardPack => "Jumbo Standard Pack",
            Self::MegaStandardPack => "Mega Standard Pack",
            Self::BuffoonPack => "Buffoon Pack",
            Self::JumboBuffoonPack => "Jumbo Buffoon Pack",
            Self::MegaBuffoonPack => "Mega Buffoon Pack",
            Self::SpectralPack => "Spectral Pack",
            Self::JumboSpectralPack => "Jumbo Spectral Pack",
            Self::MegaSpectralPack => "Mega Spectral Pack",
            Self::UncommonTag => "Uncommon Tag",
            Self::RareTag => "Rare Tag",
            Self::NegativeTag => "Negative Tag",
            Self::FoilTag => "Foil Tag",
            Self::HolographicTag => "Holographic Tag",
            Self::PolychromeTag => "Polychrome Tag",
            Self::InvestmentTag => "Investment Tag",
            Self::VoucherTag => "Voucher Tag",
            Self::BossTag => "Boss Tag",
            Self::StandardTag => "Standard Tag",
            Self::CharmTag => "Charm Tag",
            Self::MeteorTag => "Meteor Tag",
            Self::BuffoonTag => "Buffoon Tag",
            Self::HandyTag => "Handy Tag",
            Self::GarbageTag => "Garbage Tag",
            Self::EtherealTag => "Ethereal Tag",
            Self::CouponTag => "Coupon Tag",
            Self::DoubleTag => "Double Tag",
            Self::JuggleTag => "Juggle Tag",
            Self::D6Tag => "D6 Tag",
            Self::TopUpTag => "Top-up Tag",
            Self::SpeedTag => "Speed Tag",
            Self::OrbitalTag => "Orbital Tag",
            Self::EconomyTag => "Economy Tag",
            Self::SmallBlind => "Small Blind",
            Self::BigBlind => "Big Blind",
            Self::TheHook => "The Hook",
            Self::TheOx => "The Ox",
            Self::TheHouse => "The House",
            Self::TheWall => "The Wall",
            Self::TheWheel => "The Wheel",
            Self::TheArm => "The Arm",
            Self::TheClub => "The Club",
            Self::TheFish => "The Fish",
            Self::ThePsychic => "The Psychic",
            Self::TheGoad => "The Goad",
            Self::TheWater => "The Water",
            Self::TheWindow => "The Window",
            Self::TheManacle => "The Manacle",
            Self::TheEye => "The Eye",
            Self::TheMouth => "The Mouth",
            Self::ThePlant => "The Plant",
            Self::TheSerpent => "The Serpent",
            Self::ThePillar => "The Pillar",
            Self::TheNeedle => "The Needle",
            Self::TheHead => "The Head",
            Self::TheTooth => "The Tooth",
            Self::TheFlint => "The Flint",
            Self::TheMark => "The Mark",
            Self::AmberAcorn => "Amber Acorn",
            Self::VerdantLeaf => "Verdant Leaf",
            Self::VioletVessel => "Violet Vessel",
            Self::CrimsonHeart => "Crimson Heart",
            Self::CeruleanBell => "Cerulean Bell",
            Self::Hearts => "Hearts",
            Self::Clubs => "Clubs",
            Self::Diamonds => "Diamonds",
            Self::Spades => "Spades",
            Self::Rank2 => "2",
            Self::Rank3 => "3",
            Self::Rank4 => "4",
            Self::Rank5 => "5",
            Self::Rank6 => "6",
            Self::Rank7 => "7",
            Self::Rank8 => "8",
            Self::Rank9 => "9",
            Self::Rank10 => "10",
            Self::Jack => "Jack",
            Self::Queen => "Queen",
            Self::King => "King",
            Self::Ace => "Ace",
            Self::C2 => "C 2",
            Self::C3 => "C 3",
            Self::C4 => "C 4",
            Self::C5 => "C 5",
            Self::C6 => "C 6",
            Self::C7 => "C 7",
            Self::C8 => "C 8",
            Self::C9 => "C 9",
            Self::CA => "C A",
            Self::CJ => "C J",
            Self::CK => "C K",
            Self::CQ => "C Q",
            Self::CT => "C T",
            Self::D2 => "D 2",
            Self::D3 => "D 3",
            Self::D4 => "D 4",
            Self::D5 => "D 5",
            Self::D6 => "D 6",
            Self::D7 => "D 7",
            Self::D8 => "D 8",
            Self::D9 => "D 9",
            Self::DA => "D A",
            Self::DJ => "D J",
            Self::DK => "D K",
            Self::DQ => "D Q",
            Self::DT => "D T",
            Self::H2 => "H 2",
            Self::H3 => "H 3",
            Self::H4 => "H 4",
            Self::H5 => "H 5",
            Self::H6 => "H 6",
            Self::H7 => "H 7",
            Self::H8 => "H 8",
            Self::H9 => "H 9",
            Self::HA => "H A",
            Self::HJ => "H J",
            Self::HK => "H K",
            Self::HQ => "H Q",
            Self::HT => "H T",
            Self::S2 => "S 2",
            Self::S3 => "S 3",
            Self::S4 => "S 4",
            Self::S5 => "S 5",
            Self::S6 => "S 6",
            Self::S7 => "S 7",
            Self::S8 => "S 8",
            Self::S9 => "S 9",
            Self::SA => "S A",
            Self::SJ => "S J",
            Self::SK => "S K",
            Self::SQ => "S Q",
            Self::ST => "S T",
            Self::RedDeck => "Red Deck",
            Self::BlueDeck => "Blue Deck",
            Self::YellowDeck => "Yellow Deck",
            Self::GreenDeck => "Green Deck",
            Self::BlackDeck => "Black Deck",
            Self::MagicDeck => "Magic Deck",
            Self::NebulaDeck => "Nebula Deck",
            Self::GhostDeck => "Ghost Deck",
            Self::AbandonedDeck => "Abandoned Deck",
            Self::CheckeredDeck => "Checkered Deck",
            Self::ZodiacDeck => "Zodiac Deck",
            Self::PaintedDeck => "Painted Deck",
            Self::AnaglyphDeck => "Anaglyph Deck",
            Self::PlasmaDeck => "Plasma Deck",
            Self::ErraticDeck => "Erratic Deck",
            Self::ChallengeDeck => "Challenge Deck",
            Self::TheOmelette => "The Omelette",
            Self::FifteenMinuteCity => "15 Minute City",
            Self::RichGetRicher => "Rich get Richer",
            Self::OnAKnifesEdge => "On a Knife's Edge",
            Self::XRayVision => "X-ray Vision",
            Self::MadWorld => "Mad World",
            Self::LuxuryTax => "Luxury Tax",
            Self::NonPerishable => "Non-Perishable",
            Self::Medusa => "Medusa",
            Self::DoubleOrNothing => "Double or Nothing",
            Self::Typecast => "Typecast",
            Self::Inflation => "Inflation",
            Self::BramPoker => "Bram Poker",
            Self::Fragile => "Fragile",
            Self::Monolith => "Monolith",
            Self::BlastOff => "Blast Off",
            Self::FiveCardDraw => "Five-Card Draw",
            Self::GoldenNeedle => "Golden Needle",
            Self::Cruelty => "Cruelty",
            Self::Jokerless => "Jokerless",
            Self::WhiteStake => "White Stake",
            Self::RedStake => "Red Stake",
            Self::GreenStake => "Green Stake",
            Self::BlackStake => "Black Stake",
            Self::BlueStake => "Blue Stake",
            Self::PurpleStake => "Purple Stake",
            Self::OrangeStake => "Orange Stake",
            Self::GoldStake => "Gold Stake",
        }
    }

    /// Parses a deck by display name or OpenCL identifier (case-insensitive, spaces/underscores ignored).
    pub fn parse_deck(s: &str) -> Result<Self> {
        let norm = normalize_key(s);
        for &deck in &DECKS {
            if normalize_key(deck.name()) == norm || normalize_key(deck.name().trim_end_matches(" Deck")) == norm {
                return Ok(deck);
            }
        }
        Err(ImmolateError::NotFound(format!("unknown deck '{s}'")))
    }

    /// Parses a stake by display name or OpenCL identifier (case-insensitive, spaces/underscores ignored).
    pub fn parse_stake(s: &str) -> Result<Self> {
        let norm = normalize_key(s);
        for &stake in &STAKES {
            if normalize_key(stake.name()) == norm || normalize_key(stake.name().trim_end_matches(" Stake")) == norm {
                return Ok(stake);
            }
        }
        Err(ImmolateError::NotFound(format!("unknown stake '{s}'")))
    }
}

fn normalize_key(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Item {
    type Err = ImmolateError;

    fn from_str(s: &str) -> Result<Self> {
        let norm = normalize_key(s);
        for &item in ALL_ITEMS {
            if normalize_key(item.name()) == norm {
                return Ok(item);
            }
        }
        Err(ImmolateError::NotFound(format!("unknown item '{s}'")))
    }
}

/// Shop item category (`enum ShopItemType` in `lib/items.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemType {
    Joker,
    Tarot,
    Planet,
    PlayingCard,
    Spectral,
}

/// Shop item rates (`struct ShopInstance` in `lib/items.cl`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShopInstance {
    pub joker_rate: f64,
    pub tarot_rate: f64,
    pub planet_rate: f64,
    pub playing_card_rate: f64,
    pub spectral_rate: f64,
}

impl ShopInstance {
    #[inline]
    pub fn total_rate(self) -> f64 {
        self.joker_rate
            + self.tarot_rate
            + self.planet_rate
            + self.playing_card_rate
            + self.spectral_rate
    }

    #[inline]
    pub fn item_type(self, mut generated_value: f64) -> ItemType {
        if generated_value < self.joker_rate {
            return ItemType::Joker;
        }
        generated_value -= self.joker_rate;
        if generated_value < self.tarot_rate {
            return ItemType::Tarot;
        }
        generated_value -= self.tarot_rate;
        if generated_value < self.planet_rate {
            return ItemType::Planet;
        }
        generated_value -= self.planet_rate;
        if generated_value < self.playing_card_rate {
            return ItemType::PlayingCard;
        }
        ItemType::Spectral
    }
}

/// Joker rarity (`enum JokerRarity` in `lib/items.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Legendary,
}

impl fmt::Display for Rarity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Common => f.write_str("Common"),
            Self::Uncommon => f.write_str("Uncommon"),
            Self::Rare => f.write_str("Rare"),
            Self::Legendary => f.write_str("Legendary"),
        }
    }
}

/// Stickers on a joker (`struct JokerStickers` in `lib/items.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct JokerStickers {
    pub eternal: bool,
    pub perishable: bool,
    pub rental: bool,
}

/// Full joker roll info (`struct JokerData` in `lib/items.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JokerData {
    pub joker: Item,
    pub rarity: Rarity,
    pub edition: Item,
    pub stickers: JokerStickers,
}

impl Default for JokerData {
    fn default() -> Self {
        Self {
            joker: Item::Joker,
            rarity: Rarity::Common,
            edition: Item::NoEdition,
            stickers: JokerStickers::default(),
        }
    }
}

/// Item generated by a shop slot (`struct ShopItem` in `lib/items.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShopItem {
    pub item_type: ItemType,
    pub value: Item,
    pub joker: JokerData,
}

/// Weighted pool entry (`struct WeightedItem` in `lib/items.cl`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightedItem {
    pub item: Item,
    pub weight: f64,
}

/// Booster pack specification (`struct Pack` in `lib/items.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pack {
    pub pack_type: Item,
    pub size: usize,
    pub choices: usize,
}

/// Standard playing card with modifiers (`struct Card` in `lib/items.cl`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card {
    pub base: Item,
    pub enhancement: Item,
    pub edition: Item,
    pub seal: Item,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.seal != Item::NoSeal {
            write!(f, "{} ", self.seal)?;
        }
        if self.edition != Item::NoEdition {
            write!(f, "{} ", self.edition)?;
        }
        if self.enhancement != Item::NoEnhancement {
            write!(f, "{} ", self.enhancement)?;
        }
        write!(f, "{}", self.base)
    }
}

// ============================================================================
// Constant Item Pools (matching `lib/items.cl`)
// ============================================================================

pub const ENHANCEMENTS: [Item; 8] = [
    Item::BonusCard,
    Item::MultCard,
    Item::WildCard,
    Item::GlassCard,
    Item::SteelCard,
    Item::StoneCard,
    Item::GoldCard,
    Item::LuckyCard,
];

pub const CARDS: [Item; 52] = [
    Item::C2, Item::C3, Item::C4, Item::C5, Item::C6, Item::C7, Item::C8, Item::C9, Item::CA, Item::CJ, Item::CK, Item::CQ, Item::CT,
    Item::D2, Item::D3, Item::D4, Item::D5, Item::D6, Item::D7, Item::D8, Item::D9, Item::DA, Item::DJ, Item::DK, Item::DQ, Item::DT,
    Item::H2, Item::H3, Item::H4, Item::H5, Item::H6, Item::H7, Item::H8, Item::H9, Item::HA, Item::HJ, Item::HK, Item::HQ, Item::HT,
    Item::S2, Item::S3, Item::S4, Item::S5, Item::S6, Item::S7, Item::S8, Item::S9, Item::SA, Item::SJ, Item::SK, Item::SQ, Item::ST,
];

pub const SUITS: [Item; 4] = [Item::Spades, Item::Hearts, Item::Diamonds, Item::Clubs];

pub const RANKS: [Item; 13] = [
    Item::Rank2, Item::Rank3, Item::Rank4, Item::Rank5, Item::Rank6,
    Item::Rank7, Item::Rank8, Item::Rank9, Item::Rank10,
    Item::Jack, Item::Queen, Item::King, Item::Ace,
];

pub const DECK_ORDER_PRE_1_0_0_N: [Item; 52] = [
    Item::D4, Item::C4, Item::CJ, Item::HQ, Item::HA, Item::H9, Item::DQ, Item::DA, Item::D5,
    Item::CQ, Item::CA, Item::C9, Item::S6, Item::S2, Item::SA, Item::D7, Item::SK, Item::H6,
    Item::H2, Item::SQ, Item::SJ, Item::D6, Item::D2, Item::D9, Item::S7, Item::S3, Item::C6,
    Item::C2, Item::S9, Item::S5, Item::S8, Item::S4, Item::D8, Item::DJ, Item::C7, Item::ST,
    Item::H3, Item::DK, Item::CK, Item::C5, Item::D3, Item::C3, Item::HK, Item::H4, Item::H5,
    Item::HT, Item::C8, Item::HJ, Item::H7, Item::H8, Item::DT, Item::CT,
];

pub const ABANDONED_DECK_ORDER: [Item; 40] = [
    Item::C2, Item::C3, Item::C4, Item::C5, Item::C6, Item::C7, Item::C8, Item::C9, Item::CA, Item::CT,
    Item::D2, Item::D3, Item::D4, Item::D5, Item::D6, Item::D7, Item::D8, Item::D9, Item::DA, Item::DT,
    Item::H2, Item::H3, Item::H4, Item::H5, Item::H6, Item::H7, Item::H8, Item::H9, Item::HA, Item::HT,
    Item::S2, Item::S3, Item::S4, Item::S5, Item::S6, Item::S7, Item::S8, Item::S9, Item::SA, Item::ST,
];

pub const CHECKERED_DECK_ORDER: [Item; 52] = [
    Item::S2, Item::S3, Item::S4, Item::S5, Item::S6, Item::S7, Item::S8, Item::S9, Item::SA, Item::SJ, Item::SK, Item::SQ, Item::ST,
    Item::H2, Item::H3, Item::H4, Item::H5, Item::H6, Item::H7, Item::H8, Item::H9, Item::HA, Item::HJ, Item::HK, Item::HQ, Item::HT,
    Item::H2, Item::H3, Item::H4, Item::H5, Item::H6, Item::H7, Item::H8, Item::H9, Item::HA, Item::HJ, Item::HK, Item::HQ, Item::HT,
    Item::S2, Item::S3, Item::S4, Item::S5, Item::S6, Item::S7, Item::S8, Item::S9, Item::SA, Item::SJ, Item::SK, Item::SQ, Item::ST,
];

pub const PACKS_TOTAL_WEIGHT: f64 = 22.42;

pub const PACKS: [WeightedItem; 15] = [
    WeightedItem { item: Item::ArcanaPack, weight: 4.0 },
    WeightedItem { item: Item::JumboArcanaPack, weight: 2.0 },
    WeightedItem { item: Item::MegaArcanaPack, weight: 0.5 },
    WeightedItem { item: Item::CelestialPack, weight: 4.0 },
    WeightedItem { item: Item::JumboCelestialPack, weight: 2.0 },
    WeightedItem { item: Item::MegaCelestialPack, weight: 0.5 },
    WeightedItem { item: Item::StandardPack, weight: 4.0 },
    WeightedItem { item: Item::JumboStandardPack, weight: 2.0 },
    WeightedItem { item: Item::MegaStandardPack, weight: 0.5 },
    WeightedItem { item: Item::BuffoonPack, weight: 1.2 },
    WeightedItem { item: Item::JumboBuffoonPack, weight: 0.6 },
    WeightedItem { item: Item::MegaBuffoonPack, weight: 0.15 },
    WeightedItem { item: Item::SpectralPack, weight: 0.6 },
    WeightedItem { item: Item::JumboSpectralPack, weight: 0.3 },
    WeightedItem { item: Item::MegaSpectralPack, weight: 0.07 },
];

pub const PACK_INFO: [Pack; 15] = [
    Pack { pack_type: Item::ArcanaPack, size: 3, choices: 1 },
    Pack { pack_type: Item::ArcanaPack, size: 5, choices: 1 },
    Pack { pack_type: Item::ArcanaPack, size: 5, choices: 2 },
    Pack { pack_type: Item::CelestialPack, size: 3, choices: 1 },
    Pack { pack_type: Item::CelestialPack, size: 5, choices: 1 },
    Pack { pack_type: Item::CelestialPack, size: 5, choices: 2 },
    Pack { pack_type: Item::StandardPack, size: 3, choices: 1 },
    Pack { pack_type: Item::StandardPack, size: 5, choices: 1 },
    Pack { pack_type: Item::StandardPack, size: 5, choices: 2 },
    Pack { pack_type: Item::BuffoonPack, size: 2, choices: 1 },
    Pack { pack_type: Item::BuffoonPack, size: 4, choices: 1 },
    Pack { pack_type: Item::BuffoonPack, size: 4, choices: 2 },
    Pack { pack_type: Item::SpectralPack, size: 2, choices: 1 },
    Pack { pack_type: Item::SpectralPack, size: 4, choices: 1 },
    Pack { pack_type: Item::SpectralPack, size: 4, choices: 2 },
];

pub const TAROTS: [Item; 22] = [
    Item::TheFool,
    Item::TheMagician,
    Item::TheHighPriestess,
    Item::TheEmpress,
    Item::TheEmperor,
    Item::TheHierophant,
    Item::TheLovers,
    Item::TheChariot,
    Item::Justice,
    Item::TheHermit,
    Item::TheWheelOfFortune,
    Item::Strength,
    Item::TheHangedMan,
    Item::Death,
    Item::Temperance,
    Item::TheDevil,
    Item::TheTower,
    Item::TheStar,
    Item::TheMoon,
    Item::TheSun,
    Item::Judgement,
    Item::TheWorld,
];

pub const PLANETS: [Item; 12] = [
    Item::Mercury,
    Item::Venus,
    Item::Earth,
    Item::Mars,
    Item::Jupiter,
    Item::Saturn,
    Item::Uranus,
    Item::Neptune,
    Item::Pluto,
    Item::PlanetX,
    Item::Ceres,
    Item::Eris,
];

pub const LEGENDARY_JOKERS: [Item; 5] = [
    Item::Canio,
    Item::Triboulet,
    Item::Yorick,
    Item::Chicot,
    Item::Perkeo,
];

pub const DEMO_COMMON_JOKERS: [Item; 22] = [
    Item::Joker, Item::GreedyJoker, Item::LustyJoker, Item::WrathfulJoker, Item::GluttonousJoker,
    Item::SlyJoker, Item::WilyJoker, Item::DeviousJoker, Item::CraftyJoker, Item::GrosMichel,
    Item::EvenSteven, Item::OddTodd, Item::Misprint, Item::GreenJoker, Item::Photograph,
    Item::FortuneTeller, Item::Drunkard, Item::Popcorn, Item::Swashbuckler, Item::CreditCard,
    Item::Superposition, Item::RaisedFist,
];

pub const DEMO_UNCOMMON_JOKERS: [Item; 16] = [
    Item::FourFingers, Item::Banner, Item::Fibonacci, Item::Hack, Item::GiftCard,
    Item::SpareTrousers, Item::Shortcut, Item::Hologram, Item::Vagabond, Item::Ramen,
    Item::ReservedParking, Item::Bull, Item::DietCola, Item::Throwback, Item::FlowerPot,
    Item::TradingCard,
];

pub const DEMO_RARE_JOKERS: [Item; 7] = [
    Item::Seance, Item::Obelisk, Item::BaseballCard, Item::HitTheRoad,
    Item::TheTrio, Item::InvisibleJoker, Item::Brainstorm,
];

pub const DEMO_VOUCHERS: [Item; 8] = [
    Item::Overstock, Item::Hone, Item::CrystalBall, Item::Grabber,
    Item::TarotMerchant, Item::PlanetMerchant, Item::SeedMoney, Item::PaintBrush,
];

pub const V100_COMMON_JOKERS: [Item; 60] = [
    Item::Joker, Item::GreedyJoker, Item::LustyJoker, Item::WrathfulJoker, Item::GluttonousJoker,
    Item::JollyJoker, Item::ZanyJoker, Item::MadJoker, Item::CrazyJoker, Item::DrollJoker,
    Item::SlyJoker, Item::WilyJoker, Item::CleverJoker, Item::DeviousJoker, Item::CraftyJoker,
    Item::HalfJoker, Item::CreditCard, Item::Banner, Item::MysticSummit, Item::EightBall,
    Item::Misprint, Item::RaisedFist, Item::ChaosTheClown, Item::ScaryFace, Item::AbstractJoker,
    Item::DelayedGratification, Item::GrosMichel, Item::EvenSteven, Item::OddTodd, Item::Scholar,
    Item::BusinessCard, Item::Supernova, Item::RideTheBus, Item::Egg, Item::Runner,
    Item::IceCream, Item::Splash, Item::BlueJoker, Item::FacelessJoker, Item::GreenJoker,
    Item::Superposition, Item::ToDoList, Item::Cavendish, Item::RedCard, Item::SquareJoker,
    Item::RiffRaff, Item::Photograph, Item::MailInRebate, Item::Hallucination, Item::FortuneTeller,
    Item::Juggler, Item::Drunkard, Item::GoldenJoker, Item::Popcorn, Item::WalkieTalkie,
    Item::SmileyFace, Item::GoldenTicket, Item::Swashbuckler, Item::HangingChad, Item::ShootTheMoon,
];

pub const V100_UNCOMMON_JOKERS: [Item; 66] = [
    Item::JokerStencil, Item::FourFingers, Item::Mime, Item::CeremonialDagger, Item::MarbleJoker,
    Item::LoyaltyCard, Item::Dusk, Item::Fibonacci, Item::SteelJoker, Item::Hack,
    Item::Pareidolia, Item::SpaceJoker, Item::Burglar, Item::Blackboard, Item::Constellation,
    Item::Hiker, Item::CardSharp, Item::Madness, Item::Vampire, Item::Shortcut,
    Item::Hologram, Item::Vagabond, Item::Cloud9, Item::Rocket, Item::MidasMask,
    Item::Luchador, Item::GiftCard, Item::TurtleBean, Item::Erosion, Item::ReservedParking,
    Item::ToTheMoon, Item::StoneJoker, Item::LuckyCat, Item::Bull, Item::DietCola,
    Item::TradingCard, Item::FlashCard, Item::SpareTrousers, Item::Ramen, Item::Seltzer,
    Item::Castle, Item::MrBones, Item::Acrobat, Item::SockAndBuskin, Item::Troubadour,
    Item::Certificate, Item::SmearedJoker, Item::Throwback, Item::RoughGem, Item::Bloodstone,
    Item::Arrowhead, Item::OnyxAgate, Item::GlassJoker, Item::Showman, Item::FlowerPot,
    Item::MerryAndy, Item::OopsAll6s, Item::TheIdol, Item::SeeingDouble, Item::Matador,
    Item::Stuntman, Item::Satellite, Item::Cartomancer, Item::Astronomer, Item::BurntJoker,
    Item::Bootstraps,
];

pub const V100_RARE_JOKERS: [Item; 19] = [
    Item::DNA, Item::SixthSense, Item::Seance, Item::Baron, Item::Obelisk,
    Item::BaseballCard, Item::AncientJoker, Item::Campfire, Item::Blueprint, Item::WeeJoker,
    Item::HitTheRoad, Item::TheDuo, Item::TheTrio, Item::TheFamily, Item::TheOrder,
    Item::TheTribe, Item::InvisibleJoker, Item::Brainstorm, Item::DriversLicense,
];

pub const V101_COMMON_JOKERS: [Item; 61] = [
    Item::Joker, Item::GreedyJoker, Item::LustyJoker, Item::WrathfulJoker, Item::GluttonousJoker,
    Item::JollyJoker, Item::ZanyJoker, Item::MadJoker, Item::CrazyJoker, Item::DrollJoker,
    Item::SlyJoker, Item::WilyJoker, Item::CleverJoker, Item::DeviousJoker, Item::CraftyJoker,
    Item::HalfJoker, Item::CreditCard, Item::Banner, Item::MysticSummit, Item::EightBall,
    Item::Misprint, Item::RaisedFist, Item::ChaosTheClown, Item::ScaryFace, Item::AbstractJoker,
    Item::DelayedGratification, Item::GrosMichel, Item::EvenSteven, Item::OddTodd, Item::Scholar,
    Item::BusinessCard, Item::Supernova, Item::RideTheBus, Item::Egg, Item::Runner,
    Item::IceCream, Item::Splash, Item::BlueJoker, Item::FacelessJoker, Item::GreenJoker,
    Item::Superposition, Item::ToDoList, Item::Cavendish, Item::RedCard, Item::SquareJoker,
    Item::RiffRaff, Item::Photograph, Item::ReservedParking, Item::MailInRebate, Item::Hallucination,
    Item::FortuneTeller, Item::Juggler, Item::Drunkard, Item::GoldenJoker, Item::Popcorn,
    Item::WalkieTalkie, Item::SmileyFace, Item::GoldenTicket, Item::Swashbuckler, Item::HangingChad,
    Item::ShootTheMoon,
];

pub const V101_UNCOMMON_JOKERS: [Item; 64] = [
    Item::JokerStencil, Item::FourFingers, Item::Mime, Item::CeremonialDagger, Item::MarbleJoker,
    Item::LoyaltyCard, Item::Dusk, Item::Fibonacci, Item::SteelJoker, Item::Hack,
    Item::Pareidolia, Item::SpaceJoker, Item::Burglar, Item::Blackboard, Item::SixthSense,
    Item::Constellation, Item::Hiker, Item::CardSharp, Item::Madness, Item::Seance,
    Item::Vampire, Item::Shortcut, Item::Hologram, Item::Cloud9, Item::Rocket,
    Item::MidasMask, Item::Luchador, Item::GiftCard, Item::TurtleBean, Item::Erosion,
    Item::ToTheMoon, Item::StoneJoker, Item::LuckyCat, Item::Bull, Item::DietCola,
    Item::TradingCard, Item::FlashCard, Item::SpareTrousers, Item::Ramen, Item::Seltzer,
    Item::Castle, Item::MrBones, Item::Acrobat, Item::SockAndBuskin, Item::Troubadour,
    Item::Certificate, Item::SmearedJoker, Item::Throwback, Item::RoughGem, Item::Bloodstone,
    Item::Arrowhead, Item::OnyxAgate, Item::GlassJoker, Item::Showman, Item::FlowerPot,
    Item::MerryAndy, Item::OopsAll6s, Item::TheIdol, Item::SeeingDouble, Item::Matador,
    Item::Satellite, Item::Cartomancer, Item::Astronomer, Item::Bootstraps,
];

pub const V101_RARE_JOKERS: [Item; 20] = [
    Item::DNA, Item::Vagabond, Item::Baron, Item::Obelisk, Item::BaseballCard,
    Item::AncientJoker, Item::Campfire, Item::Blueprint, Item::WeeJoker, Item::HitTheRoad,
    Item::TheDuo, Item::TheTrio, Item::TheFamily, Item::TheOrder, Item::TheTribe,
    Item::Stuntman, Item::InvisibleJoker, Item::Brainstorm, Item::DriversLicense, Item::BurntJoker,
];

pub const VOUCHERS: [Item; 32] = [
    Item::Overstock, Item::OverstockPlus, Item::ClearanceSale, Item::Liquidation,
    Item::Hone, Item::GlowUp, Item::RerollSurplus, Item::RerollGlut,
    Item::CrystalBall, Item::OmenGlobe, Item::Telescope, Item::Observatory,
    Item::Grabber, Item::NachoTong, Item::Wasteful, Item::Recyclomancy,
    Item::TarotMerchant, Item::TarotTycoon, Item::PlanetMerchant, Item::PlanetTycoon,
    Item::SeedMoney, Item::MoneyTree, Item::Blank, Item::Antimatter,
    Item::MagicTrick, Item::Illusion, Item::Hieroglyph, Item::Petroglyph,
    Item::DirectorsCut, Item::Retcon, Item::PaintBrush, Item::Palette,
];

pub const SPECTRALS: [Item; 18] = [
    Item::Familiar, Item::Grim, Item::Incantation, Item::Talisman, Item::Aura,
    Item::Wraith, Item::Sigil, Item::Ouija, Item::Ectoplasm, Item::Immolate,
    Item::Ankh, Item::DejaVu, Item::Hex, Item::Trance, Item::Medium,
    Item::Cryptid, Item::Retry, Item::Retry,
];

pub const TAGS: [Item; 24] = [
    Item::UncommonTag, Item::RareTag, Item::NegativeTag, Item::FoilTag,
    Item::HolographicTag, Item::PolychromeTag, Item::InvestmentTag, Item::VoucherTag,
    Item::BossTag, Item::StandardTag, Item::CharmTag, Item::MeteorTag,
    Item::BuffoonTag, Item::HandyTag, Item::GarbageTag, Item::EtherealTag,
    Item::CouponTag, Item::DoubleTag, Item::JuggleTag, Item::D6Tag,
    Item::TopUpTag, Item::SpeedTag, Item::OrbitalTag, Item::EconomyTag,
];

pub const BOSSES: [Item; 28] = [
    Item::TheArm, Item::TheClub, Item::TheEye, Item::AmberAcorn, Item::CeruleanBell,
    Item::CrimsonHeart, Item::VerdantLeaf, Item::VioletVessel, Item::TheFish, Item::TheFlint,
    Item::TheGoad, Item::TheHead, Item::TheHook, Item::TheHouse, Item::TheManacle,
    Item::TheMark, Item::TheMouth, Item::TheNeedle, Item::TheOx, Item::ThePillar,
    Item::ThePlant, Item::ThePsychic, Item::TheSerpent, Item::TheTooth, Item::TheWall,
    Item::TheWater, Item::TheWheel, Item::TheWindow,
];

pub const POKER_HANDS: [Item; 12] = [
    Item::FlushFive, Item::FlushHouse, Item::FiveOfAKind, Item::StraightFlush,
    Item::FourOfAKind, Item::FullHouse, Item::Flush, Item::Straight,
    Item::ThreeOfAKind, Item::TwoPair, Item::Pair, Item::HighCard,
];

pub const DECKS: [Item; 16] = [
    Item::RedDeck, Item::BlueDeck, Item::YellowDeck, Item::GreenDeck,
    Item::BlackDeck, Item::MagicDeck, Item::NebulaDeck, Item::GhostDeck,
    Item::AbandonedDeck, Item::CheckeredDeck, Item::ZodiacDeck, Item::PaintedDeck,
    Item::AnaglyphDeck, Item::PlasmaDeck, Item::ErraticDeck, Item::ChallengeDeck,
];

pub const STAKES: [Item; 8] = [
    Item::WhiteStake, Item::RedStake, Item::GreenStake, Item::BlackStake,
    Item::BlueStake, Item::PurpleStake, Item::OrangeStake, Item::GoldStake,
];

/// Returns the version-appropriate common joker pool.
#[inline]
pub fn common_jokers(version: GameVersion) -> &'static [Item] {
    if version.is_demo() {
        &DEMO_COMMON_JOKERS
    } else if version.at_most(1, 0, 0, 99) {
        &V100_COMMON_JOKERS
    } else {
        &V101_COMMON_JOKERS
    }
}

/// Returns the version-appropriate uncommon joker pool.
#[inline]
pub fn uncommon_jokers(version: GameVersion) -> &'static [Item] {
    if version.is_demo() {
        &DEMO_UNCOMMON_JOKERS
    } else if version.at_most(1, 0, 0, 99) {
        &V100_UNCOMMON_JOKERS
    } else {
        &V101_UNCOMMON_JOKERS
    }
}

/// Returns the version-appropriate rare joker pool.
#[inline]
pub fn rare_jokers(version: GameVersion) -> &'static [Item] {
    if version.is_demo() {
        &DEMO_RARE_JOKERS
    } else if version.at_most(1, 0, 0, 99) {
        &V100_RARE_JOKERS
    } else {
        &V101_RARE_JOKERS
    }
}

/// Returns the version-appropriate voucher pool.
#[inline]
pub fn vouchers(version: GameVersion) -> &'static [Item] {
    if version.is_demo() {
        &DEMO_VOUCHERS
    } else {
        &VOUCHERS
    }
}

/// Complete list of all items for lookup/iteration.
pub const ALL_ITEMS: &[Item] = &[
    Item::Retry,
    Item::Joker, Item::GreedyJoker, Item::LustyJoker, Item::WrathfulJoker, Item::GluttonousJoker,
    Item::JollyJoker, Item::ZanyJoker, Item::MadJoker, Item::CrazyJoker, Item::DrollJoker,
    Item::SlyJoker, Item::WilyJoker, Item::CleverJoker, Item::DeviousJoker, Item::CraftyJoker,
    Item::HalfJoker, Item::CreditCard, Item::Banner, Item::MysticSummit, Item::EightBall,
    Item::Misprint, Item::RaisedFist, Item::ChaosTheClown, Item::ScaryFace, Item::AbstractJoker,
    Item::DelayedGratification, Item::GrosMichel, Item::EvenSteven, Item::OddTodd, Item::Scholar,
    Item::BusinessCard, Item::Supernova, Item::RideTheBus, Item::Egg, Item::Runner,
    Item::IceCream, Item::Splash, Item::BlueJoker, Item::FacelessJoker, Item::GreenJoker,
    Item::Superposition, Item::ToDoList, Item::Cavendish, Item::RedCard, Item::SquareJoker,
    Item::RiffRaff, Item::Photograph, Item::ReservedParking, Item::MailInRebate, Item::Hallucination,
    Item::FortuneTeller, Item::Juggler, Item::Drunkard, Item::GoldenJoker, Item::Popcorn,
    Item::WalkieTalkie, Item::SmileyFace, Item::GoldenTicket, Item::Swashbuckler, Item::HangingChad,
    Item::ShootTheMoon,
    Item::JokerStencil, Item::FourFingers, Item::Mime, Item::CeremonialDagger, Item::MarbleJoker,
    Item::LoyaltyCard, Item::Dusk, Item::Fibonacci, Item::SteelJoker, Item::Hack,
    Item::Pareidolia, Item::SpaceJoker, Item::Burglar, Item::Blackboard, Item::SixthSense,
    Item::Constellation, Item::Hiker, Item::CardSharp, Item::Madness, Item::Seance,
    Item::Shortcut, Item::Hologram, Item::Cloud9, Item::Rocket, Item::MidasMask,
    Item::Luchador, Item::GiftCard, Item::TurtleBean, Item::Erosion, Item::ToTheMoon,
    Item::StoneJoker, Item::LuckyCat, Item::Bull, Item::DietCola, Item::TradingCard,
    Item::FlashCard, Item::SpareTrousers, Item::Ramen, Item::Seltzer, Item::Castle,
    Item::MrBones, Item::Acrobat, Item::SockAndBuskin, Item::Troubadour, Item::Certificate,
    Item::SmearedJoker, Item::Throwback, Item::RoughGem, Item::Bloodstone, Item::Arrowhead,
    Item::OnyxAgate, Item::GlassJoker, Item::Showman, Item::FlowerPot, Item::MerryAndy,
    Item::OopsAll6s, Item::TheIdol, Item::SeeingDouble, Item::Matador, Item::Stuntman,
    Item::Satellite, Item::Cartomancer, Item::Astronomer, Item::Bootstraps,
    Item::DNA, Item::Vampire, Item::Vagabond, Item::Baron, Item::Obelisk,
    Item::BaseballCard, Item::AncientJoker, Item::Campfire, Item::Blueprint, Item::WeeJoker,
    Item::HitTheRoad, Item::TheDuo, Item::TheTrio, Item::TheFamily, Item::TheOrder,
    Item::TheTribe, Item::InvisibleJoker, Item::Brainstorm, Item::DriversLicense, Item::BurntJoker,
    Item::Canio, Item::Triboulet, Item::Yorick, Item::Chicot, Item::Perkeo,
    Item::Overstock, Item::OverstockPlus, Item::ClearanceSale, Item::Liquidation,
    Item::Hone, Item::GlowUp, Item::RerollSurplus, Item::RerollGlut,
    Item::CrystalBall, Item::OmenGlobe, Item::Telescope, Item::Observatory,
    Item::Grabber, Item::NachoTong, Item::Wasteful, Item::Recyclomancy,
    Item::TarotMerchant, Item::TarotTycoon, Item::PlanetMerchant, Item::PlanetTycoon,
    Item::SeedMoney, Item::MoneyTree, Item::Blank, Item::Antimatter,
    Item::MagicTrick, Item::Illusion, Item::Hieroglyph, Item::Petroglyph,
    Item::DirectorsCut, Item::Retcon, Item::PaintBrush, Item::Palette,
    Item::TheFool, Item::TheMagician, Item::TheHighPriestess, Item::TheEmpress, Item::TheEmperor,
    Item::TheHierophant, Item::TheLovers, Item::TheChariot, Item::Justice, Item::TheHermit,
    Item::TheWheelOfFortune, Item::Strength, Item::TheHangedMan, Item::Death, Item::Temperance,
    Item::TheDevil, Item::TheTower, Item::TheStar, Item::TheMoon, Item::TheSun,
    Item::Judgement, Item::TheWorld,
    Item::Mercury, Item::Venus, Item::Earth, Item::Mars, Item::Jupiter, Item::Saturn,
    Item::Uranus, Item::Neptune, Item::Pluto, Item::PlanetX, Item::Ceres, Item::Eris,
    Item::Pair, Item::ThreeOfAKind, Item::FullHouse, Item::FourOfAKind, Item::Flush, Item::Straight,
    Item::TwoPair, Item::StraightFlush, Item::HighCard, Item::FiveOfAKind, Item::FlushHouse, Item::FlushFive,
    Item::Familiar, Item::Grim, Item::Incantation, Item::Talisman, Item::Aura, Item::Wraith,
    Item::Sigil, Item::Ouija, Item::Ectoplasm, Item::Immolate, Item::Ankh, Item::DejaVu,
    Item::Hex, Item::Trance, Item::Medium, Item::Cryptid, Item::TheSoul, Item::BlackHole,
    Item::NoEnhancement, Item::BonusCard, Item::MultCard, Item::WildCard, Item::GlassCard,
    Item::SteelCard, Item::StoneCard, Item::GoldCard, Item::LuckyCard,
    Item::NoSeal, Item::GoldSeal, Item::RedSeal, Item::BlueSeal, Item::PurpleSeal,
    Item::NoEdition, Item::Foil, Item::Holographic, Item::Polychrome, Item::Negative,
    Item::ArcanaPack, Item::JumboArcanaPack, Item::MegaArcanaPack,
    Item::CelestialPack, Item::JumboCelestialPack, Item::MegaCelestialPack,
    Item::StandardPack, Item::JumboStandardPack, Item::MegaStandardPack,
    Item::BuffoonPack, Item::JumboBuffoonPack, Item::MegaBuffoonPack,
    Item::SpectralPack, Item::JumboSpectralPack, Item::MegaSpectralPack,
    Item::UncommonTag, Item::RareTag, Item::NegativeTag, Item::FoilTag, Item::HolographicTag,
    Item::PolychromeTag, Item::InvestmentTag, Item::VoucherTag, Item::BossTag, Item::StandardTag,
    Item::CharmTag, Item::MeteorTag, Item::BuffoonTag, Item::HandyTag, Item::GarbageTag,
    Item::EtherealTag, Item::CouponTag, Item::DoubleTag, Item::JuggleTag, Item::D6Tag,
    Item::TopUpTag, Item::SpeedTag, Item::OrbitalTag, Item::EconomyTag,
    Item::SmallBlind, Item::BigBlind,
    Item::TheHook, Item::TheOx, Item::TheHouse, Item::TheWall, Item::TheWheel,
    Item::TheArm, Item::TheClub, Item::TheFish, Item::ThePsychic, Item::TheGoad,
    Item::TheWater, Item::TheWindow, Item::TheManacle, Item::TheEye, Item::TheMouth,
    Item::ThePlant, Item::TheSerpent, Item::ThePillar, Item::TheNeedle, Item::TheHead,
    Item::TheTooth, Item::TheFlint, Item::TheMark,
    Item::AmberAcorn, Item::VerdantLeaf, Item::VioletVessel, Item::CrimsonHeart, Item::CeruleanBell,
    Item::Hearts, Item::Clubs, Item::Diamonds, Item::Spades,
    Item::Rank2, Item::Rank3, Item::Rank4, Item::Rank5, Item::Rank6,
    Item::Rank7, Item::Rank8, Item::Rank9, Item::Rank10,
    Item::Jack, Item::Queen, Item::King, Item::Ace,
    Item::C2, Item::C3, Item::C4, Item::C5, Item::C6, Item::C7, Item::C8, Item::C9, Item::CA, Item::CJ, Item::CK, Item::CQ, Item::CT,
    Item::D2, Item::D3, Item::D4, Item::D5, Item::D6, Item::D7, Item::D8, Item::D9, Item::DA, Item::DJ, Item::DK, Item::DQ, Item::DT,
    Item::H2, Item::H3, Item::H4, Item::H5, Item::H6, Item::H7, Item::H8, Item::H9, Item::HA, Item::HJ, Item::HK, Item::HQ, Item::HT,
    Item::S2, Item::S3, Item::S4, Item::S5, Item::S6, Item::S7, Item::S8, Item::S9, Item::SA, Item::SJ, Item::SK, Item::SQ, Item::ST,
    Item::RedDeck, Item::BlueDeck, Item::YellowDeck, Item::GreenDeck,
    Item::BlackDeck, Item::MagicDeck, Item::NebulaDeck, Item::GhostDeck,
    Item::AbandonedDeck, Item::CheckeredDeck, Item::ZodiacDeck, Item::PaintedDeck,
    Item::AnaglyphDeck, Item::PlasmaDeck, Item::ErraticDeck, Item::ChallengeDeck,
    Item::TheOmelette, Item::FifteenMinuteCity, Item::RichGetRicher, Item::OnAKnifesEdge,
    Item::XRayVision, Item::MadWorld, Item::LuxuryTax, Item::NonPerishable,
    Item::Medusa, Item::DoubleOrNothing, Item::Typecast, Item::Inflation,
    Item::BramPoker, Item::Fragile, Item::Monolith, Item::BlastOff,
    Item::FiveCardDraw, Item::GoldenNeedle, Item::Cruelty, Item::Jokerless,
    Item::WhiteStake, Item::RedStake, Item::GreenStake, Item::BlackStake,
    Item::BlueStake, Item::PurpleStake, Item::OrangeStake, Item::GoldStake,
];
