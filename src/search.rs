//! Multi-threaded native Rust CPU seed searcher matching `search.cl` semantics.

use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use crate::error::{ImmolateError, Result};
use crate::instance::{GameInstance, GameVersion};
use crate::seed::{Seed, TOTAL_SEEDS};

/// Trait implemented by native Rust seed filters (mirroring `long filter(instance* inst)`).
///
/// Any closure `Fn(&mut GameInstance) -> i64 + Sync` automatically implements `Filter`.
pub trait Filter: Sync {
    fn evaluate(&self, inst: &mut GameInstance) -> i64;
}

impl<F> Filter for F
where
    F: Fn(&mut GameInstance) -> i64 + Sync,
{
    #[inline]
    fn evaluate(&self, inst: &mut GameInstance) -> i64 {
        self(inst)
    }
}

/// Configuration for a CPU-based parallel seed search.
#[derive(Debug, Clone)]
pub struct CpuSearchConfig {
    pub starting_seed: Seed,
    pub num_seeds: u64,
    pub cutoff: i64,
    pub fixed_cutoff: bool,
    /// Number of worker threads (`0` uses available CPU parallelism).
    pub threads: usize,
    pub version: GameVersion,
    /// Print `SEED (SCORE)` to stdout as matches are found, matching `search.cl`.
    pub print_matches: bool,
}

impl Default for CpuSearchConfig {
    fn default() -> Self {
        Self {
            starting_seed: Seed::empty(),
            num_seeds: TOTAL_SEEDS,
            cutoff: 1,
            fixed_cutoff: false,
            threads: 0,
            version: GameVersion::default(),
            print_matches: false,
        }
    }
}

/// A seed that met or exceeded the active cutoff during a search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedMatch {
    pub seed: Seed,
    pub score: i64,
}

/// Result of a CPU seed search.
#[derive(Debug, Clone)]
pub struct CpuSearchResult {
    pub matches: Vec<SeedMatch>,
    pub seeds_searched: u64,
    pub elapsed: Duration,
    pub final_cutoff: i64,
}

/// Runs `filter` across `config.num_seeds` starting from `config.starting_seed` on CPU threads.
pub fn search_cpu<F: Filter>(filter: &F, config: &CpuSearchConfig) -> Result<CpuSearchResult> {
    let start_idx = config.starting_seed.tell();
    let max_possible = TOTAL_SEEDS.saturating_sub(start_idx);
    let actual_count = config.num_seeds.min(max_possible);
    if actual_count == 0 {
        return Ok(CpuSearchResult {
            matches: Vec::new(),
            seeds_searched: 0,
            elapsed: Duration::ZERO,
            final_cutoff: config.cutoff,
        });
    }

    let num_threads = if config.threads == 0 {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    } else {
        config.threads
    }
    .min(actual_count as usize)
    .max(1);

    let shared_cutoff = AtomicI64::new(config.cutoff);
    let started = Instant::now();

    let per_thread_matches: Vec<Vec<(u64, SeedMatch)>> = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(num_threads);
        let base_chunk = actual_count / (num_threads as u64);
        let rem = actual_count % (num_threads as u64);

        let mut offset = 0u64;
        for t in 0..num_threads {
            let len = base_chunk + if (t as u64) < rem { 1 } else { 0 };
            let chunk_start = start_idx + offset;
            offset += len;

            let cutoff_ref = &shared_cutoff;
            handles.push(scope.spawn(move || {
                let mut local_matches = Vec::new();
                for i in 0..len {
                    let seed_idx = chunk_start + i;
                    let Some(seed) = Seed::from_index(seed_idx) else {
                        break;
                    };
                    let mut inst = GameInstance::with_version(seed, config.version);
                    let score = filter.evaluate(&mut inst);
                    let cur_cutoff = cutoff_ref.load(Ordering::Relaxed);
                    if score >= cur_cutoff {
                        if config.print_matches {
                            println!("{seed} ({score})");
                        }
                        local_matches.push((seed_idx, SeedMatch { seed, score }));
                        if !config.fixed_cutoff && score > cur_cutoff {
                            cutoff_ref.fetch_max(score, Ordering::AcqRel);
                        }
                    }
                }
                local_matches
            }));
        }

        handles
            .into_iter()
            .map(|h| {
                h.join().map_err(|_| {
                    ImmolateError::InvalidArgument("worker thread panicked during search".to_string())
                })
            })
            .collect::<Result<Vec<_>>>()
    })?;

    let elapsed = started.elapsed();
    let mut combined: Vec<(u64, SeedMatch)> = per_thread_matches.into_iter().flatten().collect();
    combined.sort_by_key(|(idx, _)| *idx);
    let matches = combined.into_iter().map(|(_, m)| m).collect();

    Ok(CpuSearchResult {
        matches,
        seeds_searched: actual_count,
        elapsed,
        final_cutoff: shared_cutoff.load(Ordering::Acquire),
    })
}
