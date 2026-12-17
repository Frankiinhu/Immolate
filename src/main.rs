use std::path::PathBuf;
use std::process;

use immolate::analyzer::{
    analyze_consumable_queues, analyze_seed, AnalyzerConfig, PerkeoAnalyzerConfig,
};
use immolate::error::{ImmolateError, Result};
use immolate::filters::BuiltinFilter;
use immolate::instance::GameVersion;
use immolate::items::Item;
use immolate::opencl::{
    list_cl_filters, list_devices, run_opencl_search, OpenClFilterSource, OpenClSearchConfig,
};
use immolate::search::{search_cpu, CpuSearchConfig};
use immolate::seed::{Seed, TOTAL_SEEDS};

const BANNER: &str = "Immolate Beta v1.0.1f.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    OpenCl,
    Cpu,
    Analyze,
    PerkeoAnalyze,
    ListDevices,
    ListFilters,
    Help,
}

struct CliArgs {
    mode: Mode,
    filter: String,
    filter_file: Option<PathBuf>,
    starting_seed: Seed,
    num_seeds: u64,
    cutoff: i64,
    fixed_cutoff: bool,
    platform_id: usize,
    device_id: usize,
    num_groups: usize,
    threads: usize,
    cache_size: Option<usize>,
    version: Option<GameVersion>,
    deck: Item,
    stake: Item,
    max_ante: usize,
    cards_per_ante: Option<usize>,
    repo_dir: Option<PathBuf>,
}

impl Default for CliArgs {
    fn default() -> Self {
        Self {
            mode: Mode::OpenCl,
            filter: "erratic_flush_five".to_string(),
            filter_file: None,
            starting_seed: Seed::empty(),
            num_seeds: TOTAL_SEEDS,
            cutoff: 1,
            fixed_cutoff: false,
            platform_id: 0,
            device_id: 0,
            num_groups: 16,
            threads: 0,
            cache_size: None,
            version: None,
            deck: Item::RedDeck,
            stake: Item::GoldStake,
            max_ante: 8,
            cards_per_ante: None,
            repo_dir: None,
        }
    }
}

fn print_help() {
    println!(
        "\
Valid command line arguments:
-h, --help         Shows this help dialog.
-f <F>             Sets the filter used by Immolate to F. Defaults to erratic_flush_five.
--filter-file <P>  Uses a custom .cl filter file at path P (OpenCL mode).
-s <S>             Sets the starting seed to S. Defaults to empty seed. Use \"random\" for a random starting seed.
-n <N>             Sets the number of seeds to search to N. Defaults to full seed pool.
-c <C>             Sets the cutoff score for a seed to be printed to C. Defaults to 1.
--fixed-cutoff     Keeps the cutoff fixed instead of raising it on higher-scoring seeds.
-p <P>             Sets the platform ID of the CL device being used to P. Defaults to 0.
-d <D>             Sets the device ID of the CL device being used to D. Defaults to 0.
-g <G>             Sets the number of thread groups to G. Defaults to 16. Increasing this might help Immolate run faster.
--cache-size <N>   Sets CACHE_SIZE for OpenCL kernel compilation.
--game-version <V> Sets Balatro version as v1.v2.v3.v4 (e.g. 1.0.1.6 or 1.0.0.14).
--repo-dir <DIR>   Path to Immolate repository root containing lib/ and filters/.
--list_devices     Lists information about the detected CL devices.
--list_filters     Lists all built-in Rust and OpenCL filters.

Native CPU / Analysis options:
--cpu              Runs the filter natively on the CPU using Rust threads (no OpenCL required).
--threads <T>      Number of CPU worker threads (0 = automatic).
--analyze <S>      Prints a full seed analysis for seed S using the native Rust engine.
--perkeo-analyze <S> Prints consumable/joker generator queues for seed S.
--deck <DECK>      Deck for --analyze (default: Red Deck).
--stake <STAKE>    Stake for --analyze (default: Gold Stake).
--antes <N>        Number of antes for --analyze / --perkeo-analyze (default: 8).
--cards <N>        Shop cards per ante override for --analyze."
    );
}

fn next_val<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| ImmolateError::InvalidArgument(format!("missing value for {flag}")))
}

fn parse_version(s: &str) -> Result<GameVersion> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return Err(ImmolateError::InvalidArgument(format!(
            "invalid game version '{s}', expected v1.v2.v3.v4 (e.g. 1.0.1.6)"
        )));
    }
    let parse_part = |p: &str| {
        p.parse::<u32>()
            .map_err(|_| ImmolateError::InvalidArgument(format!("invalid version component '{p}'")))
    };
    Ok(GameVersion::new(
        parse_part(parts[0])?,
        parse_part(parts[1])?,
        parse_part(parts[2])?,
        parse_part(parts[3])?,
    ))
}

fn parse_args() -> Result<CliArgs> {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut cfg = CliArgs::default();
    let mut i = 0;

    while i < raw.len() {
        let arg = raw[i].as_str();
        match arg {
            "-h" | "--help" => {
                cfg.mode = Mode::Help;
                return Ok(cfg);
            }
            "--list_devices" | "--list-devices" => {
                cfg.mode = Mode::ListDevices;
                return Ok(cfg);
            }
            "--list_filters" | "--list-filters" => {
                cfg.mode = Mode::ListFilters;
            }
            "--cpu" => {
                cfg.mode = Mode::Cpu;
            }
            "--analyze" => {
                cfg.mode = Mode::Analyze;
                let s = next_val(&raw, &mut i, arg)?;
                cfg.starting_seed = if s == "random" {
                    Seed::random()
                } else {
                    Seed::new(s)?
                };
            }
            "--perkeo-analyze" => {
                cfg.mode = Mode::PerkeoAnalyze;
                let s = next_val(&raw, &mut i, arg)?;
                cfg.starting_seed = if s == "random" {
                    Seed::random()
                } else {
                    Seed::new(s)?
                };
            }
            "-f" => {
                cfg.filter = next_val(&raw, &mut i, arg)?.to_string();
            }
            "--filter-file" => {
                cfg.filter_file = Some(PathBuf::from(next_val(&raw, &mut i, arg)?));
            }
            "-s" => {
                let s = next_val(&raw, &mut i, arg)?;
                if s == "random" {
                    cfg.starting_seed = Seed::random();
                } else {
                    match Seed::new(s) {
                        Ok(seed) => cfg.starting_seed = seed,
                        Err(_) => eprintln!("Warning: Inputted seed is not valid, ignoring..."),
                    }
                }
            }
            "-n" => {
                let v = next_val(&raw, &mut i, arg)?;
                cfg.num_seeds = v.parse::<u64>().map_err(|_| {
                    ImmolateError::InvalidArgument(format!("invalid seed count '{v}'"))
                })?;
            }
            "-c" => {
                let v = next_val(&raw, &mut i, arg)?;
                cfg.cutoff = v.parse::<i64>().map_err(|_| {
                    ImmolateError::InvalidArgument(format!("invalid cutoff '{v}'"))
                })?;
            }
            "--fixed-cutoff" => {
                cfg.fixed_cutoff = true;
            }
            "-p" => {
                let v = next_val(&raw, &mut i, arg)?;
                cfg.platform_id = v.parse::<usize>().map_err(|_| {
                    ImmolateError::InvalidArgument(format!("invalid platform ID '{v}'"))
                })?;
            }
            "-d" => {
                let v = next_val(&raw, &mut i, arg)?;
                cfg.device_id = v.parse::<usize>().map_err(|_| {
                    ImmolateError::InvalidArgument(format!("invalid device ID '{v}'"))
                })?;
            }
            "-g" => {
                let v = next_val(&raw, &mut i, arg)?;
                cfg.num_groups = v.parse::<usize>().map_err(|_| {
                    ImmolateError::InvalidArgument(format!("invalid group count '{v}'"))
                })?;
            }
            "--threads" => {
                let v = next_val(&raw, &mut i, arg)?;
                cfg.threads = v.parse::<usize>().map_err(|_| {
                    ImmolateError::InvalidArgument(format!("invalid thread count '{v}'"))
                })?;
            }
            "--cache-size" => {
                let v = next_val(&raw, &mut i, arg)?;
                cfg.cache_size = Some(v.parse::<usize>().map_err(|_| {
                    ImmolateError::InvalidArgument(format!("invalid cache size '{v}'"))
                })?);
            }
            "--game-version" => {
                cfg.version = Some(parse_version(next_val(&raw, &mut i, arg)?)?);
            }
            "--deck" => {
                cfg.deck = Item::parse_deck(next_val(&raw, &mut i, arg)?)?;
            }
            "--stake" => {
                cfg.stake = Item::parse_stake(next_val(&raw, &mut i, arg)?)?;
            }
            "--antes" => {
                let v = next_val(&raw, &mut i, arg)?;
                cfg.max_ante = v.parse::<usize>().map_err(|_| {
                    ImmolateError::InvalidArgument(format!("invalid ante count '{v}'"))
                })?;
            }
            "--cards" => {
                let v = next_val(&raw, &mut i, arg)?;
                cfg.cards_per_ante = Some(v.parse::<usize>().map_err(|_| {
                    ImmolateError::InvalidArgument(format!("invalid cards per ante '{v}'"))
                })?);
            }
            "--repo-dir" => {
                cfg.repo_dir = Some(PathBuf::from(next_val(&raw, &mut i, arg)?));
            }
            other => {
                return Err(ImmolateError::InvalidArgument(format!(
                    "unknown argument '{other}' (use -h for help)"
                )));
            }
        }
        i += 1;
    }

    Ok(cfg)
}

fn run() -> Result<()> {
    println!("{BANNER}");
    let args = parse_args()?;

    match args.mode {
        Mode::Help => {
            print_help();
        }
        Mode::ListDevices => {
            let devices = list_devices()?;
            if devices.is_empty() {
                println!("No OpenCL devices found.");
            } else {
                for dev in devices {
                    println!(
                        "Platform ID {}, Device ID {}\nName: {}\nVendor: {}\nCompute Units: {}\nClock Frequency: {}MHz",
                        dev.platform_id,
                        dev.device_id,
                        dev.name,
                        dev.vendor,
                        dev.compute_units,
                        dev.clock_frequency_mhz
                    );
                }
            }
        }
        Mode::ListFilters => {
            println!("Built-in Rust filters:");
            for (name, _) in BuiltinFilter::ALL {
                println!("  {name}");
            }
            if let Ok(cl_filters) = list_cl_filters(args.repo_dir.as_deref()) {
                println!("\nOpenCL filters (filters/*.cl):");
                for name in cl_filters {
                    println!("  {name}");
                }
            }
        }
        Mode::Analyze => {
            let mut cfg = AnalyzerConfig::default();
            cfg.deck = args.deck;
            cfg.stake = args.stake;
            cfg.max_ante = args.max_ante;
            if let Some(cards) = args.cards_per_ante {
                cfg.cards_per_ante = vec![cards; args.max_ante];
            } else if cfg.cards_per_ante.len() < args.max_ante {
                cfg.cards_per_ante.resize(args.max_ante, 50);
            }
            if let Some(v) = args.version {
                cfg.version = v;
            }
            let report = analyze_seed(args.starting_seed, &cfg);
            println!("Seed: {} ({}, {})", report.seed, report.deck, report.stake);
            print!("{report}");
        }
        Mode::PerkeoAnalyze => {
            let mut cfg = PerkeoAnalyzerConfig::default();
            cfg.max_ante = args.max_ante;
            if let Some(v) = args.version {
                cfg.version = v;
            }
            let report = analyze_consumable_queues(args.starting_seed, &cfg);
            println!("Seed: {}", report.seed);
            print!("{report}");
        }
        Mode::Cpu => {
            let filter = BuiltinFilter::from_name(&args.filter).ok_or_else(|| {
                ImmolateError::NotFound(format!(
                    "built-in Rust filter '{}' not found (run --list_filters)",
                    args.filter
                ))
            })?;
            let config = CpuSearchConfig {
                starting_seed: args.starting_seed,
                num_seeds: args.num_seeds,
                cutoff: args.cutoff,
                fixed_cutoff: args.fixed_cutoff,
                threads: args.threads,
                version: args.version.unwrap_or_default(),
                print_matches: true,
            };
            println!("Starting CPU searcher...");
            let res = search_cpu(&filter, &config)?;
            println!("Done in {:.6}s", res.elapsed.as_secs_f64());
        }
        Mode::OpenCl => {
            let filter = match args.filter_file {
                Some(path) => OpenClFilterSource::File(path),
                None => OpenClFilterSource::Named(args.filter),
            };
            let config = OpenClSearchConfig {
                filter,
                starting_seed: args.starting_seed,
                num_seeds: args.num_seeds as i64,
                cutoff: args.cutoff,
                fixed_cutoff: args.fixed_cutoff,
                cache_size: args.cache_size,
                version: args.version,
                platform_id: args.platform_id,
                device_id: args.device_id,
                num_groups: args.num_groups,
                include_dir: args.repo_dir,
            };
            println!("Building program...");
            println!("Starting searcher...");
            let summary = run_opencl_search(&config)?;
            println!("Done in {:.6}s", summary.elapsed.as_secs_f64());
        }
    }

    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}
