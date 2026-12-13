use std::fmt::Write;

use crate::sha256::Sha256;
use crate::{
    ascending, clusters, constant, descending, duplicates, exponential, log_normal, log_uniform,
    multimodal, normal, pareto, uniform, zipf, GeneratedKey, GeneratorError, Mode,
};

/// Version of the manifest lines. Change it when a field or the hashed bytes change.
const MANIFEST_FORMAT: u32 = 1;

/// Distribution of the generated keys. Each variant has the parameters of the function with the same
/// name.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Distribution<K> {
    Uniform { low: K, high: K },
    LogUniform { low: K, high: K },
    Normal { mean: f64, deviation: f64 },
    LogNormal { log_mean: f64, log_deviation: f64 },
    Exponential { mean: f64 },
    Pareto { minimum: f64, shape: f64 },
    Zipf { ranks: u64, exponent: f64 },
    Multimodal { modes: Vec<Mode> },
    Duplicates { values: Vec<K> },
    Constant { key: K },
    Clusters { ranges: Vec<(K, K)> },
}

/// Arrangement of the generated keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// The keys stay in the order of the generator.
    Generated,
    Ascending,
    Descending,
}

/// Everything that determines an input. The same specification gives the same bits everywhere.
#[derive(Debug, Clone, PartialEq)]
pub struct InputSpec<K> {
    pub distribution: Distribution<K>,
    pub order: Order,
    pub count: usize,
    /// A constant distribution does not use the seed.
    pub seed: u64,
}

/// Generated keys with their specification and their hash. The fields cannot change, so a manifest
/// line always describes the keys.
#[derive(Debug, Clone)]
pub struct Input<K> {
    spec: InputSpec<K>,
    keys: Vec<K>,
    sha256: String,
}

impl<K: GeneratedKey> InputSpec<K> {
    /// Generate the keys, arrange them and calculate their hash.
    pub fn build(self) -> Result<Input<K>, GeneratorError> {
        let (count, seed) = (self.count, self.seed);
        let keys = match &self.distribution {
            &Distribution::Uniform { low, high } => uniform(low, high, count, seed),
            &Distribution::LogUniform { low, high } => log_uniform(low, high, count, seed),
            &Distribution::Normal { mean, deviation } => normal(mean, deviation, count, seed),
            &Distribution::LogNormal {
                log_mean,
                log_deviation,
            } => log_normal(log_mean, log_deviation, count, seed),
            &Distribution::Exponential { mean } => exponential(mean, count, seed),
            &Distribution::Pareto { minimum, shape } => pareto(minimum, shape, count, seed),
            &Distribution::Zipf { ranks, exponent } => zipf(ranks, exponent, count, seed),
            Distribution::Multimodal { modes } => multimodal(modes, count, seed),
            Distribution::Duplicates { values } => duplicates(values, count, seed),
            &Distribution::Constant { key } => Ok(constant(key, count)),
            Distribution::Clusters { ranges } => clusters(ranges, count, seed),
        }?;
        let keys = match self.order {
            Order::Generated => keys,
            Order::Ascending => ascending(keys),
            Order::Descending => descending(keys),
        };
        let sha256 = hash_keys(&keys);
        Ok(Input {
            spec: self,
            keys,
            sha256,
        })
    }
}

impl<K: GeneratedKey> Input<K> {
    pub fn spec(&self) -> &InputSpec<K> {
        &self.spec
    }

    pub fn keys(&self) -> &[K] {
        &self.keys
    }

    /// Result of [`hash_keys`] for these keys.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// Return one JSON object without a line break. A manifest is a text file with one object per line.
    ///
    /// Keys are written as the hexadecimal value of their bits, because JSON has no NaN and no signed
    /// zero in every reader. The seed and the number of ranks are strings, because many readers round
    /// large integers. Other parameters are numbers that give the same `f64` when they are read.
    pub fn manifest_line(&self) -> String {
        let order = match self.spec.order {
            Order::Generated => "generated",
            Order::Ascending => "ascending",
            Order::Descending => "descending",
        };
        format!(
            "{{\"format\":{MANIFEST_FORMAT},\"dtype\":\"{}\",\"count\":{},\"seed\":\"{}\",\
             \"order\":\"{order}\",\"distribution\":{{{}}},\"sha256\":\"{}\"}}",
            K::NAME,
            self.spec.count,
            self.spec.seed,
            distribution_fields(&self.spec.distribution),
            self.sha256,
        )
    }
}

/// Return the SHA-256 of the keys in lowercase hexadecimal.
///
/// The hashed bytes are the original bits of each key in little-endian order, without separator or
/// header. They are the bytes of the array in memory on a little-endian machine.
pub fn hash_keys<K: GeneratedKey>(keys: &[K]) -> String {
    const CHUNK_KEYS: usize = 8_192;
    let mut hash = Sha256::new();
    let mut bytes = Vec::new();
    for chunk in keys.chunks(CHUNK_KEYS) {
        bytes.clear();
        chunk.iter().for_each(|key| key.append_bytes(&mut bytes));
        hash.update(&bytes);
    }
    hash.finish()
}

/// Return the fields of the JSON object that describes a distribution.
fn distribution_fields<K: GeneratedKey>(distribution: &Distribution<K>) -> String {
    match distribution {
        Distribution::Uniform { low, high } => bound_fields("uniform", *low, *high),
        Distribution::LogUniform { low, high } => bound_fields("log_uniform", *low, *high),
        Distribution::Normal { mean, deviation } => {
            format!(r#""name":"normal","mean":{mean:?},"deviation":{deviation:?}"#)
        }
        Distribution::LogNormal {
            log_mean,
            log_deviation,
        } => format!(
            r#""name":"log_normal","log_mean":{log_mean:?},"log_deviation":{log_deviation:?}"#
        ),
        Distribution::Exponential { mean } => format!(r#""name":"exponential","mean":{mean:?}"#),
        Distribution::Pareto { minimum, shape } => {
            format!(r#""name":"pareto","minimum":{minimum:?},"shape":{shape:?}"#)
        }
        Distribution::Zipf { ranks, exponent } => {
            format!(r#""name":"zipf","ranks":"{ranks}","exponent":{exponent:?}"#)
        }
        Distribution::Multimodal { modes } => {
            let modes = json_list(modes, |mode| {
                let Mode {
                    mean,
                    deviation,
                    weight,
                } = mode;
                format!(r#"{{"mean":{mean:?},"deviation":{deviation:?},"weight":{weight:?}}}"#)
            });
            format!(r#""name":"multimodal","modes":{modes}"#)
        }
        Distribution::Duplicates { values } => {
            let values = json_list(values, |&value| json_key(value));
            format!(r#""name":"duplicates","values":{values}"#)
        }
        Distribution::Constant { key } => {
            format!(r#""name":"constant","key":{}"#, json_key(*key))
        }
        Distribution::Clusters { ranges } => {
            let ranges = json_list(ranges, |&(low, high)| {
                format!("[{},{}]", json_key(low), json_key(high))
            });
            format!(r#""name":"clusters","ranges":{ranges}"#)
        }
    }
}

fn bound_fields<K: GeneratedKey>(name: &str, low: K, high: K) -> String {
    format!(
        r#""name":"{name}","low":{},"high":{}"#,
        json_key(low),
        json_key(high)
    )
}

fn json_list<T>(items: &[T], json: impl Fn(&T) -> String) -> String {
    let items: Vec<String> = items.iter().map(json).collect();
    format!("[{}]", items.join(","))
}

/// Return the bits of a key as a JSON string with all hexadecimal digits.
fn json_key<K: GeneratedKey>(key: K) -> String {
    let mut bytes = Vec::new();
    key.append_bytes(&mut bytes);
    let mut digits = String::new();
    for byte in bytes.iter().rev() {
        write!(digits, "{byte:02x}").expect("writing to a string cannot fail");
    }
    format!("\"0x{digits}\"")
}
