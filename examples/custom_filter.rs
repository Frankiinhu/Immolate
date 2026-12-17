use immolate::prelude::*;

fn main() -> immolate::Result<()> {
    // Search the first 5,000 seeds starting from "1" for an Ante 1 Buffoon Pack
    // or shop containing Perkeo / a Legendary Joker from Arcana/Spectral packs.
    let config = CpuSearchConfig {
        starting_seed: Seed::new("1")?,
        num_seeds: 5_000,
        cutoff: 1,
        fixed_cutoff: true,
        threads: 0,
        version: GameVersion::v1_0_1f(),
        print_matches: true,
    };

    let result = search_cpu(
        &|inst: &mut GameInstance| {
            let mut souls = 0i64;
            inst.next_pack(1); // first pack is always Buffoon Pack
            for _ in 0..3 {
                let Some(pack) = inst.next_pack(1).pack_info() else {
                    continue;
                };
                let cards = match pack.pack_type {
                    Item::ArcanaPack => inst.arcana_pack(pack.size, 1),
                    Item::SpectralPack => inst.spectral_pack(pack.size, 1),
                    _ => continue,
                };
                souls += cards.into_iter().filter(|&c| c == Item::TheSoul).count() as i64;
            }
            souls
        },
        &config,
    )?;

    println!(
        "Searched {} seeds in {:.3}s, found {} matches.",
        result.seeds_searched,
        result.elapsed.as_secs_f64(),
        result.matches.len()
    );
    Ok(())
}
