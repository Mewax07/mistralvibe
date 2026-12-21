# mistralvibe

Librairie Rust sans dépendances externes pour générer des nombres aléatoires avec trois niveaux de compromis entre vitesse et résistance.

## Niveaux

| Niveau | Algorithme | Usage conseillé |
| --- | --- | --- |
| `Rapid` | xoshiro256++ | Simulations, jeux et valeurs non sensibles |
| `Balanced` | ChaCha12 | Usage général avec un compromis vitesse/résistance |
| `Resistant` | ChaCha20 | Tokens et valeurs sensibles |

`Rapid` n’est pas cryptographiquement sûr. `Balanced` et `Resistant` le sont si la graine reste secrète et provient de l’OS.

> Aucun générateur déterministe n’est impossible à « reverse engineer ». La résistance dépend surtout du secret de la graine et de la protection de l’état.

## Utilisation

```rust
use mistralvibe::{Level, Rng};

fn main() -> std::io::Result<()> {
    let mut rng = Rng::from_entropy(Level::Balanced)?;

    let number = rng.next_u64();
    let dice = rng.gen_range(1..=6);
    println!("nombre={number}, dé={dice}");
    Ok(())
}
```

`from_seed` produit un flux reproductible pour les tests. `from_entropy` utilise `/dev/urandom` sur Unix ; sur les autres plateformes, elle renvoie `io::ErrorKind::Unsupported`.

## Vérifications

```sh
cargo test
```
