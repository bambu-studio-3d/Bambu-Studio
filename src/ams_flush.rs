pub struct FlushJob {
    pub color_changes: u32,
    pub base_mm3_per_swap: f64,
    pub multiplier: f64,
    pub prime_tower_g: f64,
}

pub fn estimate_waste_grams(job: &FlushJob) -> f64 {
    // PLA density ~1.24 g/cm^3 => 0.00124 g/mm^3
    let flush_mm3 = (job.color_changes as f64) * job.base_mm3_per_swap * job.multiplier;
    let flush_g = flush_mm3 * 0.00124;
    flush_g + job.prime_tower_g
}
