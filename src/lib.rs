#![forbid(unsafe_code)]

//! Générateurs de nombres aléatoires sans dépendances externes.
//!
//! [`Level::Rapid`] privilégie la vitesse, [`Level::Balanced`] offre un
//! compromis et [`Level::Resistant`] privilégie la résistance.
//!
//! > Aucun générateur déterministe n’est impossible à inverser. La sécurité
//! > dépend surtout du secret de la graine et de la protection de son état.

mod chacha;
mod rapid;

use chacha::ChaChaRng;
use rapid::RapidRng;
use std::io;
use std::ops::RangeInclusive;

/// Niveau de compromis entre vitesse et résistance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Level {
    /// xoshiro256++ : très rapide, mais non cryptographiquement sûr.
    Rapid,
    /// ChaCha12 : bon compromis pour un usage général.
    Balanced,
    /// ChaCha20 : plus lent, recommandé pour les valeurs sensibles.
    Resistant,
}

/// Générateur de nombres aléatoires paramétré par un [`Level`].
#[derive(Clone, Debug)]
pub struct Rng {
    inner: Inner,
}

#[derive(Clone, Debug)]
enum Inner {
    Rapid(RapidRng),
    Balanced(ChaChaRng<6>),   // Six doubles tours : ChaCha12.
    Resistant(ChaChaRng<10>), // Dix doubles tours : ChaCha20.
}

impl Rng {
    /// Crée un générateur avec une graine et un nonce issus de l’OS.
    ///
    /// Sur Unix, la source est `/dev/urandom`. Sur les autres plateformes,
    /// cette méthode renvoie [`io::ErrorKind::Unsupported`].
    pub fn from_entropy(level: Level) -> io::Result<Self> {
        let mut material = [0; 44];
        fill_os_bytes(&mut material)?;

        let mut seed = [0; 32];
        seed.copy_from_slice(&material[..32]);
        let mut nonce = [0; 12];
        nonce.copy_from_slice(&material[32..]);

        Ok(Self::from_parts(level, seed, nonce))
    }

    /// Crée un générateur déterministe à partir d’une graine de 32 octets.
    ///
    /// À niveau et graine identiques, le flux produit est identique.
    pub fn from_seed(level: Level, seed: [u8; 32]) -> Self {
        Self::from_parts(level, seed, [0; 12])
    }

    fn from_parts(level: Level, seed: [u8; 32], nonce: [u8; 12]) -> Self {
        let inner = match level {
            Level::Rapid => Inner::Rapid(RapidRng::from_seed(seed)),
            Level::Balanced => Inner::Balanced(ChaChaRng::from_seed(seed, nonce)),
            Level::Resistant => Inner::Resistant(ChaChaRng::from_seed(seed, nonce)),
        };
        Self { inner }
    }

    /// Retourne le niveau de ce générateur.
    pub fn level(&self) -> Level {
        match self.inner {
            Inner::Rapid(_) => Level::Rapid,
            Inner::Balanced(_) => Level::Balanced,
            Inner::Resistant(_) => Level::Resistant,
        }
    }

    /// Génère un nombre aléatoire sur 64 bits.
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        match &mut self.inner {
            Inner::Rapid(rng) => rng.next_u64(),
            Inner::Balanced(rng) => rng.next_u64(),
            Inner::Resistant(rng) => rng.next_u64(),
        }
    }

    /// Génère un nombre aléatoire sur 32 bits.
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Remplit un tampon avec des octets aléatoires.
    #[inline]
    pub fn fill_bytes(&mut self, dest: &mut [u8]) {
        match &mut self.inner {
            Inner::Rapid(rng) => rng.fill_bytes(dest),
            Inner::Balanced(rng) => rng.fill_bytes(dest),
            Inner::Resistant(rng) => rng.fill_bytes(dest),
        }
    }

    /// Génère un nombre dans une plage inclusive, sans biais.
    ///
    /// # Paniques
    ///
    /// Panique si la plage est vide.
    ///
    /// # Example
    ///
    /// ```
    /// use mistralvibe::{Level, Rng};
    ///
    /// let mut rng = Rng::from_seed(Level::Balanced, [7; 32]);
    /// let dice = rng.gen_range(1..=6);
    /// assert!((1..=6).contains(&dice));
    /// ```
    #[inline]
    pub fn gen_range(&mut self, range: RangeInclusive<u64>) -> u64 {
        let start = *range.start();
        let end = *range.end();
        assert!(start <= end, "la plage doit contenir au moins une valeur");

        let span = end.wrapping_sub(start).wrapping_add(1);
        if span == 0 {
            // Plage complète : 0..=u64::MAX, soit 2^64 valeurs.
            return self.next_u64();
        }

        // Réduction de Lemire, sans division modulo dans la boucle.
        let threshold = span.wrapping_neg() % span;
        loop {
            let product = (self.next_u64() as u128) * (span as u128);
            let low = product as u64;
            if low < threshold {
                continue;
            }
            return start + (product >> 64) as u64;
        }
    }
}

#[cfg(unix)]
fn fill_os_bytes(bytes: &mut [u8]) -> io::Result<()> {
    use std::io::Read;

    std::fs::File::open("/dev/urandom")?.read_exact(bytes)
}

#[cfg(not(unix))]
fn fill_os_bytes(_bytes: &mut [u8]) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "la source d’entropie système n’est pas disponible sur cette plateforme",
    ))
}
