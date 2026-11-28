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

- `src/model.rs` : Projet, SousEnsemble (+ surcharges des préférences)
- `src/prefs.rs` : préférences (JSON dans `~/.config/volets/preferences.json`) et base des bois
- `src/calc.rs` : vantaux, lames, débit, volumes, poids, temps, coûts
- `src/pages.rs` : les 6 pages de saisie (assistant + panneau de propriétés)
- `src/view.rs` : vue de face (clic = ouvrir un vantail) et vue de dessus alignée
- `src/app.rs` : fenêtre, menus, panneaux, sauvegarde/chargement (JSON, extension `.volets`)

## Notes de calcul (v0.3)

- Provençaux : deux couches croisées (lames verticales à l'extérieur, horizontales à l'intérieur), chacune de la moitié de l'épaisseur du volet.
- Volets à lames (clef) : profil toupie rainure + languette 6 mm, chanfreins 45°, largeur de lame = visible + languette double.
- La pose n'est pas comprise dans le prix du volet (ligne séparée).
- Les préférences sont dans `~/.config/volets/preferences.json` ; après une mise à jour, utiliser « Valeurs par défaut » puis « Enregistrer » pour récupérer les nouveaux prix.
- Finition : faces et chants extérieurs en plusieurs couches après assemblage ; languettes et rainures des lames prépeintes avant assemblage en une couche ; Xyloprim (1 couche) pour le châtaignier et l'exotique ; pots de 1 / 2,5 / 5 L arrondis au volume minimal.
- Jeu entre lames : la lame gonfle des deux côtés, le jeu d'un joint = dilatation d'une lame (au moins le jeu inter-lame des préférences) ; il est compris dans la largeur du vantail (cellule = lame visible + jeu).
- Emboîture (volets à clef uniquement) : une lame horizontale rainurée en haut de chaque vantail ; les lames verticales sont raccourcies et portent une languette d'about (25 min par vantail par défaut).
