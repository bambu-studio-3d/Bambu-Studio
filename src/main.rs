mod ams_flush;
use ams_flush::{estimate_waste_grams, FlushJob};

fn flag_f64(args: &[String], k: &str, def: f64) -> f64 {
    args.windows(2).find(|w| w[0] == k).and_then(|w| w[1].parse().ok()).unwrap_or(def)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let changes = flag_f64(&args, "--changes", 36.0) as u32;
    let mult = flag_f64(&args, "--multiplier", 0.8);
    let tower = if args.iter().any(|a| a == "--prime-tower") { 14.5 } else { 0.0 };

    let job = FlushJob { color_changes: changes, base_mm3_per_swap: 280.0, multiplier: mult, prime_tower_g: tower };
    println!(
        "BambuStudio AMS | swaps={} | mult={:.2} | est_purge={:.1}g",
        job.color_changes, job.multiplier, estimate_waste_grams(&job)
    );
}
