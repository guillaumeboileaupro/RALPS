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
    (0..count)
        .map(|_| draw_key(&mut random, &mut draw))
        .collect()
}

/// Draw again until the value is a key.
pub fn draw_key<K>(
    random: &mut SplitMix64,
    mut draw: impl FnMut(&mut SplitMix64) -> Option<K>,
) -> K {
    loop {
        if let Some(key) = draw(random) {
            return key;
        }
    }
}

/// Choice of an index with given weights. Probabilities are multiples of 2^-53.
pub struct WeightedChoice {
    /// Cumulative probabilities. The last one is 1.
    limits: Vec<f64>,
}

impl WeightedChoice {
    /// Return `None` unless the weights are not negative and their sum is positive and finite.
    pub fn new(weights: impl IntoIterator<Item = f64>) -> Option<Self> {
        let mut total = 0.0;
        let mut limits = Vec::new();
        for weight in weights {
            if weight.is_nan() || weight < 0.0 {
                return None;
            }
            total += weight;
            limits.push(total);
        }
        if !(total > 0.0 && total.is_finite()) {
            return None;
        }
        // Scaling the limits instead of the random number stays precise for subnormal weights.
        limits.iter_mut().for_each(|limit| *limit /= total);
        Some(Self { limits })
    }

    pub fn choose(&self, random: &mut SplitMix64) -> usize {
        let position = random.unit();
        self.limits
            .iter()
            .take_while(|&&limit| limit <= position)
            .count()
    }
}
