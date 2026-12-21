#[derive(Clone, Debug)]
pub(crate) struct RapidRng {
    state: [u64; 4],
}

impl RapidRng {
    pub(crate) fn from_seed(seed: [u8; 32]) -> Self {
        let mut state = [
            u64::from_le_bytes(seed[0..8].try_into().unwrap()),
            u64::from_le_bytes(seed[8..16].try_into().unwrap()),
            u64::from_le_bytes(seed[16..24].try_into().unwrap()),
            u64::from_le_bytes(seed[24..32].try_into().unwrap()),
        ];

        // L’état tout à zéro est le seul état invalide de xoshiro.
        if state == [0; 4] {
            state[0] = 0x9e37_79b9_7f4a_7c15;
        }

        Self { state }
    }

    #[inline]
    pub(crate) fn next_u64(&mut self) -> u64 {
        // xoshiro256++ : sortie rapide, mais état facilement récupérable.
        let result = self.state[0]
            .wrapping_add(self.state[3])
            .rotate_left(23)
            .wrapping_add(self.state[0]);
        let temporary = self.state[1] << 17;

        self.state[2] ^= self.state[0];
        self.state[3] ^= self.state[1];
        self.state[1] ^= self.state[2];
        self.state[0] ^= self.state[3];
        self.state[2] ^= temporary;
        self.state[3] = self.state[3].rotate_left(45);

        result
    }

    #[inline]
    pub(crate) fn fill_bytes(&mut self, dest: &mut [u8]) {
        let mut offset = 0;
        while offset + 8 <= dest.len() {
            dest[offset..offset + 8].copy_from_slice(&self.next_u64().to_le_bytes());
            offset += 8;
        }

        let remainder = &mut dest[offset..];
        if !remainder.is_empty() {
            let bytes = self.next_u64().to_le_bytes();
            remainder.copy_from_slice(&bytes[..remainder.len()]);
        }
    }
}
