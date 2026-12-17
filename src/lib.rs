//! # Immolate (Rust Interface)
//!
//! Complete Rust interface and native engine for **Immolate**, the Balatro seed
//! searcher and analyzer.
//!
//! This crate exposes two complementary layers:
//! - **OpenCL Host Runner ([`opencl`])**: dynamically loads the system OpenCL
//!   runtime (`OpenCL.dll` / `libOpenCL.so`), lists devices, compiles `search.cl`
//!   with any `.cl` filter from `filters/`, custom `.cl` file, or inline filter,
//!   and executes GPU/CPU kernels.
//! - **Native Rust Balatro RNG Engine ([`instance`], [`items`], [`seed`], [`rng`], [`cache`], [`search`], [`analyzer`], [`filters`])**:
//!   1:1 Rust port of `lib/*.cl` and all built-in filters in `filters/*.cl`,
//!   supporting multi-threaded CPU searching via [`search_cpu`] and structured
//!   seed analysis via [`analyze_seed`] and [`analyze_consumable_queues`].

pub mod analyzer;
pub mod cache;
pub mod error;
pub mod filters;
pub mod instance;
pub mod items;
pub mod opencl;
pub mod rng;
pub mod search;
pub mod seed;

pub use analyzer::{
    analyze_consumable_queues, analyze_seed, AnalyzerConfig, AnteAnalysis, AnteQueues,
    ConsumableOutcome, ConsumableQueuesAnalysis, GeneratorQueue, PackAnalysis, PackContents,
    PerkeoAnalyzerConfig, RerollQueueAnalysis, SeedAnalysis, ShopSlotAnalysis, TagAnalysis,
};
pub use cache::{NodeKey, NodeSegment, RandomType, RngCache, RngNode, RngSource};
pub use error::{ImmolateError, Result};
pub use filters::BuiltinFilter;
pub use instance::{GameInstance, GameVersion, InstanceParams};
pub use items::{
    Card, Item, ItemType, JokerData, JokerStickers, Pack, Rarity, ShopInstance, ShopItem,
    WeightedItem,
};
pub use opencl::{
    list_cl_filters, list_devices, run_opencl_search, OpenClDeviceInfo, OpenClDeviceType,
    OpenClFilterSource, OpenClSearchConfig, OpenClSearchSummary,
};
pub use rng::{fract, pseudohash, pseudohash_bytes, pseudohash_legacy, round_digits, LuaRandom};
pub use search::{search_cpu, CpuSearchConfig, CpuSearchResult, Filter, SeedMatch};
pub use seed::{Seed, MAX_SEED_LEN, NUM_CHARS, SEED_CHARS, TOTAL_SEEDS};

/// Convenient re-exports for writing Rust seed filters and scripts.
pub mod prelude {
    pub use crate::analyzer::{
        analyze_consumable_queues, analyze_seed, AnalyzerConfig, PerkeoAnalyzerConfig,
    };
    pub use crate::cache::{RandomType, RngSource};
    pub use crate::filters::BuiltinFilter;
    pub use crate::instance::{GameInstance, GameVersion};
    pub use crate::items::{Card, Item, ItemType, JokerData, Pack, Rarity, ShopItem};
    pub use crate::opencl::{
        list_cl_filters, list_devices, run_opencl_search, OpenClFilterSource, OpenClSearchConfig,
    };
    pub use crate::search::{search_cpu, CpuSearchConfig, Filter, SeedMatch};
    pub use crate::seed::Seed;
}
