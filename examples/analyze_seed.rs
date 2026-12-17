use immolate::prelude::*;

fn main() -> immolate::Result<()> {
    let seed_str = std::env::args().nth(1).unwrap_or_else(|| "ALEEB".to_string());
    let seed = Seed::new(&seed_str)?;

    let mut cfg = AnalyzerConfig::default();
    cfg.deck = Item::GhostDeck;
    cfg.stake = Item::GoldStake;
    cfg.max_ante = 4;

    let analysis = analyze_seed(seed, &cfg);
    println!("Analysis for {seed} ({}, {}):", analysis.deck, analysis.stake);
    print!("{analysis}");
    Ok(())
}
