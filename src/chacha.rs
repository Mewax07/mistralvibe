const BLOCK_SIZE: usize = 64;

#[derive(Clone, Debug)]
pub(crate) struct ChaChaRng<const DOUBLE_ROUNDS: usize> {
    state: [u32; 16],
    buffer: [u8; BLOCK_SIZE],
    index: usize,
}

impl<const DOUBLE_ROUNDS: usize> ChaChaRng<DOUBLE_ROUNDS> {
    pub(crate) fn from_seed(key: [u8; 32], nonce: [u8; 12]) -> Self {
        let mut state = [0; 16];
        state[..4].copy_from_slice(&[0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574]);

        for index in 0..8 {
            let bytes = key[index * 4..index * 4 + 4].try_into().unwrap();
            state[4 + index] = u32::from_le_bytes(bytes);
        }
        for index in 0..3 {
            let bytes = nonce[index * 4..index * 4 + 4].try_into().unwrap();
            state[13 + index] = u32::from_le_bytes(bytes);
        }

        Self {
            state,
            buffer: [0; BLOCK_SIZE],
            index: BLOCK_SIZE,
        }
    }

    #[inline]
    pub(crate) fn next_u64(&mut self) -> u64 {
        if self.index > BLOCK_SIZE - 8 {
            self.refill();
        }
        let bytes = self.buffer[self.index..self.index + 8].try_into().unwrap();
        self.index += 8;
        u64::from_le_bytes(bytes)
    }

    #[inline]
    pub(crate) fn fill_bytes(&mut self, dest: &mut [u8]) {
        let mut remaining = dest;
        while !remaining.is_empty() {
            if self.index == BLOCK_SIZE {
                if remaining.len() >= BLOCK_SIZE {
                    // Génère directement un bloc complet dans la destination.
                    let block = self.next_block();
                    remaining[..BLOCK_SIZE].copy_from_slice(&block);
                    remaining = &mut remaining[BLOCK_SIZE..];
                    continue;
                }
                self.refill();
            }

            let count = remaining.len().min(BLOCK_SIZE - self.index);
            let start = self.index;
            remaining[..count].copy_from_slice(&self.buffer[start..start + count]);
            self.index += count;
            remaining = &mut remaining[count..];
        }
    }

    #[inline]
    fn next_block(&mut self) -> [u8; BLOCK_SIZE] {
        self.state[12] = self.state[12]
            .checked_add(1)
            .expect("le compteur ChaCha a atteint sa limite");
        self.block()
    }

    #[inline]
    fn refill(&mut self) {
        self.buffer = self.next_block();
        self.index = 0;
    }

    #[inline]
    fn block(&self) -> [u8; BLOCK_SIZE] {
        let mut working = self.state;

        for _ in 0..DOUBLE_ROUNDS {
            // Quatre tours de colonnes, puis quatre tours de diagonales.
            quarter_round(&mut working, 0, 4, 8, 12);
            quarter_round(&mut working, 1, 5, 9, 13);
            quarter_round(&mut working, 2, 6, 10, 14);
            quarter_round(&mut working, 3, 7, 11, 15);
            quarter_round(&mut working, 0, 5, 10, 15);
            quarter_round(&mut working, 1, 6, 11, 12);
            quarter_round(&mut working, 2, 7, 8, 13);
            quarter_round(&mut working, 3, 4, 9, 14);
        }

        let mut output = [0; BLOCK_SIZE];
        for index in 0..16 {
            let word = working[index].wrapping_add(self.state[index]);
            output[index * 4..index * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        output
    }
}

#[inline]
fn quarter_round(state: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    state[a] = state[a].wrapping_add(state[b]);
    state[d] = (state[d] ^ state[a]).rotate_left(16);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_left(12);
    state[a] = state[a].wrapping_add(state[b]);
    state[d] = (state[d] ^ state[a]).rotate_left(8);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_left(7);
}

#[cfg(test)]
mod tests {
    use super::ChaChaRng;

    #[test]
    fn chacha20_known_answer() {
        let key = core::array::from_fn(|index| index as u8);
        let mut rng = ChaChaRng::<10>::from_seed(key, [0; 12]);
        let mut output = [0; 64];
        rng.fill_bytes(&mut output);

        let expected = [
            0x18, 0xb8, 0x42, 0x31, 0xad, 0xe6, 0xa6, 0xd1, 0x13, 0x61, 0x5c, 0x61, 0xaf, 0x43,
            0x4e, 0x27, 0xf8, 0xb1, 0xf3, 0xf5, 0xe1, 0xad, 0x5b, 0x5c, 0xec, 0xf8, 0xfc, 0x12,
            0x2a, 0x35, 0x75, 0x5c, 0x72, 0x08, 0x08, 0x6d, 0xd1, 0xee, 0x3c, 0x5d, 0x9d, 0x81,
            0x58, 0x24, 0x64, 0x0e, 0x00, 0x3c, 0x9b, 0xa0, 0xf6, 0x5e, 0xde, 0x5d, 0x59, 0xce,
            0x0d, 0x2a, 0x4a, 0x7f, 0x31, 0x95, 0x5a, 0xcd,
        ];
        assert_eq!(output, expected);
    }

    #[test]
    fn buffered_reads_are_continuous() {
        let key = [7; 32];
        let nonce = [3; 12];
        let mut whole = ChaChaRng::<10>::from_seed(key, nonce);
        let mut split = ChaChaRng::<10>::from_seed(key, nonce);
        let mut expected = [0; 130];
        let mut actual = [0; 130];

        whole.fill_bytes(&mut expected);
        for chunk in actual.chunks_mut(7) {
            split.fill_bytes(chunk);
        }

        assert_eq!(actual, expected);
    }
}
