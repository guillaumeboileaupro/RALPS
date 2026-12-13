# Validation strategy

- [u32 detailed cases](../validation/u32.md)
- [u64 detailed cases](../validation/u64.md)
- [i32 detailed cases](../validation/i32.md)
- [i64 detailed cases](../validation/i64.md)
- [f32 detailed cases](../validation/f32.md)
- [f64 detailed cases](../validation/f64.md)

936 planned cases across six types, thirteen distributions, four strategies and three sizes. These supplement edge tests for empty, singleton, extremes, NaNs, signed zeros, infinities, subnormals, integer overflow and adversarial boundaries. Correctness is mandatory; performance superiority is not. Cases are specifications, not executed tests. Use Proptest and differential reference sorting; record failures and seeds.
