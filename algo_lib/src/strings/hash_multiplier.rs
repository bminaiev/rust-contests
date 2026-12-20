use crate::misc::rand::Random;

pub(super) fn random_multiplier(limit: u64) -> u64 {
    let mut rnd = Random::new_time_seed();
    // Mix the short time seed into the high bits.
    rnd.gen_u64();
    // Exclude byte values and their negatives.
    256 + rnd.gen_u64() % (limit - 512)
}

pub(super) fn default_multiplier() -> i32 {
    // Fits the common contest primes and stays odd for wrapping arithmetic.
    random_multiplier(998_244_353) as i32 | 1
}
