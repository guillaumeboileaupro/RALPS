//! Checks the network of the global leaves of P13.4 on the processor: the same index arithmetic as the shader, with
//! the comparisons whose partner is past the end of the leaf skipped. By the 0-1 principle, a comparison network that
//! sorts every sequence of zeros and ones sorts every sequence, so every 0-1 sequence of up to 14 keys is checked.

use ralps_gpu::network_steps;

/// The pairs of one step, as the shader computes them from the pair index.
fn compare(keys: &mut [u64], block: usize, stride: usize, size: usize) {
    for pair in 0..size / 2 {
        let below = pair & (stride - 1);
        let index = ((pair - below) << 1) | below;
        let partner = if stride * 2 == block {
            index ^ (block - 1)
        } else {
            index | stride
        };
        assert!(partner > index && index < size && partner < size);
        if partner >= keys.len() {
            continue;
        }
        if keys[index] > keys[partner] {
            keys.swap(index, partner);
        }
    }
}

fn network_sort(keys: &mut [u64]) {
    let size = keys.len().next_power_of_two();
    for (block, stride) in network_steps(size) {
        compare(keys, block, stride, size);
    }
}

#[test]
fn the_steps_go_from_blocks_of_two_to_the_whole_leaf() {
    assert_eq!(network_steps(1), []);
    assert_eq!(network_steps(2), [(2, 1)]);
    assert_eq!(
        network_steps(8),
        [(2, 1), (4, 2), (4, 1), (8, 4), (8, 2), (8, 1)]
    );
    for bits in 1..20_u32 {
        let steps = network_steps(1 << bits);
        assert_eq!(steps.len() as u32, bits * (bits + 1) / 2);
    }
}

#[test]
fn every_zero_one_sequence_of_any_length_is_sorted() {
    for length in 0..=14_usize {
        for pattern in 0..1_u32 << length {
            let mut keys: Vec<u64> = (0..length)
                .map(|bit| u64::from(pattern >> bit & 1))
                .collect();
            network_sort(&mut keys);
            assert!(
                keys.windows(2).all(|pair| pair[0] <= pair[1]),
                "{length} {pattern:b}"
            );
        }
    }
}

#[test]
fn lengths_around_powers_of_two_are_sorted() {
    let mut state = 7_u64;
    for length in [4_095, 4_096, 4_097, 5_000, 8_191, 8_193, 12_289] {
        let mut keys: Vec<u64> = (0..length)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                (state >> 33) % 97
            })
            .collect();
        let mut expected = keys.clone();
        expected.sort_unstable();
        network_sort(&mut keys);
        assert_eq!(keys, expected, "{length}");
    }
}
