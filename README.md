# Volets

Outil de chiffrage et de débit pour volets bois (Rust + egui).

## Prérequis (Linux Mint)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libgl1-mesa-dev
```

## Lancer

```bash
cargo run
cargo test
```

## AppImage

```bash
./scripts/build-appimage.sh   # produit build/Volets-<arch>.AppImage
```

## Structure

- `src/model.rs` : Projet, SousEnsemble, estimation (prix provisoires à calibrer)
- `src/pages.rs` : les 6 pages de saisie (assistant + panneau de propriétés)
- `src/view.rs` : dessin des volets
- `src/app.rs` : fenêtre, menus, panneaux, sauvegarde/chargement (JSON, extension `.volets`)
