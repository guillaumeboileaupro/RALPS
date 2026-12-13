/// SplitMix64 sequence. It uses only integer operations, so a seed gives the same keys everywhere.
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    /// Return an unbiased integer from 0 to `last`, both included.
    pub fn up_to(&mut self, last: u64) -> u64 {
        let Some(count) = last.checked_add(1) else {
            return self.next();
        };
        // 2^64 mod count products are rejected, so each result keeps the same number of products.
        let rejected = count.wrapping_neg() % count;
        loop {
            let product = u128::from(self.next()) * u128::from(count);
            if product as u64 >= rejected {
                return (product >> 64) as u64;
            }
        }
    }

    /// Return a multiple of 2^-53 in [0, 1).
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// Return true with probability `part / whole`.
    pub fn accept(&mut self, part: u64, whole: u64) -> bool {
        self.up_to(whole - 1) < part
    }
}

/// Draw again until `count` values are keys.
pub fn sample<K>(
    count: usize,
    seed: u64,
    mut draw: impl FnMut(&mut SplitMix64) -> Option<K>,
) -> Vec<K> {
    let mut random = SplitMix64::new(seed);
    std::iter::repeat_with(|| draw(&mut random))
        .flatten()
        .take(count)
        .collect()
}
