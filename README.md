# Jeu de duel en Rust

Petit jeu en terminal fait en Rust pour le cours.
Deux joueurs s'affrontent en essayant d'arrêter un compteur au bon moment pour faire le plus de dégâts possible.

## Lancer le projet

```bash
cargo run -- --name1 Michel --name2 Jacques
```

Options principales :

- `--name1` : nom du joueur 1
- `--name2` : nom du joueur 2
- `--vitality` : points de vie de départ
- `--objectifs` : nombre d'objectifs par manche
- `--strength` : force de départ
- `--speed` : vitesse du compteur

## Commandes utiles

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

## CREATEUR(NOUS)

 Omar Montino et Nicolas Lebihan.
