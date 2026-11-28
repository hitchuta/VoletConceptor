//! Calcul d'un sous-ensemble : largeurs de vantaux, lames, débit, volumes,
//! poids, temps et coûts. Toutes les cotes en mm sauf mention contraire.

use crate::model::*;
use crate::prefs::Preferences;

/// (épaisseur brute, épaisseur finie maximale) des plateaux courants.
const TABLE_BRUT: [(f32, f32); 6] = [
    (18.0, 14.0),
    (27.0, 24.0),
    (34.0, 32.0),
    (41.0, 37.0),
    (54.0, 50.0),
    (65.0, 60.0),
];

#[derive(Clone, Debug)]
pub struct VantailCalc {
    /// Position du bord gauche du parement (0 = bord gauche du tableau).
    pub x0_mm: f32,
    /// Largeur du parement extérieur.
    pub largeur_mm: f32,
    /// Lames verticales : largeurs visibles, de gauche à droite.
    pub lames: Vec<f32>,
    /// Provençaux uniquement : lames horizontales intérieures, de bas en haut.
    pub lames_h: Vec<f32>,
    pub charniere_gauche: bool,
}

#[derive(Clone, Debug)]
pub struct Piece {
    pub vantail: Option<usize>,
    pub libelle: String,
    pub nb: usize,
    pub largeur_fini: f32,
    pub epaisseur_fini: f32,
    pub longueur_fini: f32,
    pub largeur_brut: f32,
    pub epaisseur_brut: f32,
    pub longueur_brut: f32,
    /// Périmètre supplémentaire dû aux languettes / rainures (mm), pour la peinture.
    pub profil_mm: f32,
}

impl Piece {
    pub fn avec_profil(mut self, mm: f32) -> Self {
        self.profil_mm = mm;
        self
    }
    /// Languettes et rainures, prépeintes avant assemblage (m²).
    pub fn surface_languettes_m2(&self) -> f32 {
        self.nb as f32 * self.profil_mm * self.longueur_fini / 1e6
    }
    pub fn volume_fini_m3(&self) -> f32 {
        self.nb as f32 * self.largeur_fini * self.epaisseur_fini * self.longueur_fini / 1e9
    }
    pub fn volume_brut_m3(&self) -> f32 {
        self.nb as f32 * self.largeur_brut * self.epaisseur_brut * self.longueur_brut / 1e9
    }
}

#[derive(Clone, Debug, Default)]
pub struct StatsVantail {
    pub surface_m2: f32,
    pub volume_fini_m3: f32,
    pub poids_kg: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Calcul {
    pub erreur: Option<String>,
    pub avertissements: Vec<String>,
    /// Provençaux : lames verticales extérieures + lames horizontales intérieures.
    pub provencal: bool,
    pub mi_bois: bool,
    pub rapporte: bool,
    pub jeu_exterieur: f32,
    pub jeu_battement: f32,
    pub largeur_lame: f32,
    pub hauteur_vantail: f32,
    pub vantaux: Vec<VantailCalc>,
    pub nb_lames: usize,
    pub humidite_moyenne: f32,
    pub dilatation_mm: f32,
    pub jeu_entre_lames: f32,
    pub nb_gonds_par_vantail: u32,
    pub nb_gonds: u32,
    pub nb_pentures: u32,
    pub nb_arrets: u32,
    pub nb_battements: u32,
    pub nb_espagnolettes: u32,
    pub emboiture: bool,
    /// Hauteur de la lame d'emboîture (0 = sans emboîture).
    pub emboiture_mm: f32,
    pub largeur_couvre_joint: f32,
    /// Faces + chants extérieurs des vantaux (finition complète après assemblage).
    pub surface_peinture_m2: f32,
    /// Languettes et rainures des lames, prépeintes avant assemblage (une couche).
    pub surface_prepeint_m2: f32,
    pub pieces: Vec<Piece>,
    pub surface_m2: f32,
    pub volume_fini_m3: f32,
    pub poids_kg: f32,
    pub par_vantail: Vec<StatsVantail>,
    pub volume_brut_m3: f32,
    pub volume_commande_m3: f32,
    pub cout_bois: f32,
    pub cout_quincaillerie: f32,
    pub cout_finition: f32,
    pub finition_detail: Vec<String>,
    /// (étape, heures) de fabrication, pose exclue
    pub temps: Vec<(String, f32)>,
    pub heures: f32,
    pub heures_pose: f32,
    pub cout_main_oeuvre: f32,
    pub cout_pose: f32,
}

impl Calcul {
    /// Prix d'achat : bois + quincaillerie + finition.
    pub fn achats(&self) -> f32 {
        self.cout_bois + self.cout_quincaillerie + self.cout_finition
    }
    /// Prix de vente de la fourniture, marge exprimée en % du prix de vente.
    pub fn vente_fourniture(&self, p: &Preferences) -> f32 {
        let m = (p.marge_fournitures_pct / 100.0).clamp(0.0, 0.95);
        self.achats() / (1.0 - m)
    }
    /// Vente du volet hors pose : main-d'œuvre + fourniture avec marge.
    pub fn vente_volet(&self, p: &Preferences) -> f32 {
        self.cout_main_oeuvre + self.vente_fourniture(p)
    }
    /// Bénéfice = main-d'œuvre vendue (fabrication + pose) + marge sur fournitures.
    pub fn benefice(&self, p: &Preferences) -> f32 {
        self.cout_main_oeuvre + self.cout_pose + (self.vente_fourniture(p) - self.achats())
    }
}

/// Répartit `longueur` en lames de `visible` ; si ça ne tombe pas juste,
/// les deux lames extérieures sont recoupées à parts égales.
pub fn repartir(longueur: f32, visible: f32) -> Vec<f32> {
    let pleines = (longueur / visible + 1e-3).floor() as usize;
    if pleines == 0 {
        return vec![longueur];
    }
    let reste = longueur - pleines as f32 * visible;
    if reste < 0.5 {
        return vec![longueur / pleines as f32; pleines];
    }
    let n = pleines + 1;
    if n == 2 {
        return vec![longueur / 2.0; 2];
    }
    let ext = (visible + reste) / 2.0;
    let mut v = vec![visible; n];
    v[0] = ext;
    v[n - 1] = ext;
    v
}

/// Largeur réelle (corps) de chaque lame à partir des cellules : on retire la
/// moitié du jeu à chaque joint.
pub fn corps(cellules: &[f32], jeu: f32) -> Vec<f32> {
    let n = cellules.len();
    cellules
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let mut w = *l;
            if i > 0 {
                w -= jeu / 2.0;
            }
            if i + 1 < n {
                w -= jeu / 2.0;
            }
            w.max(1.0)
        })
        .collect()
}

fn epaisseur_brute(fini: f32, longueur: f32, p: &Preferences) -> f32 {
    if longueur > p.grande_longueur_mm {
        // grandes longueurs : 5 mm de perte entre brut et fini
        TABLE_BRUT
            .iter()
            .map(|t| t.0)
            .find(|b| *b >= fini + 5.0)
            .unwrap_or(fini + 5.0)
    } else {
        TABLE_BRUT
            .iter()
            .find(|t| t.1 >= fini)
            .map(|t| t.0)
            .unwrap_or(fini + 5.0)
    }
}

#[allow(clippy::too_many_arguments)]
fn piece(vantail: Option<usize>, libelle: String, nb: usize, l: f32, e: f32, long: f32, p: &Preferences) -> Piece {
    let long = long.max(10.0);
    Piece {
        vantail,
        libelle,
        nb,
        largeur_fini: l,
        epaisseur_fini: e,
        longueur_fini: long,
        largeur_brut: l + p.surcote_largeur_brut_mm,
        epaisseur_brut: epaisseur_brute(e, long, p),
        longueur_brut: long + p.surcote_longueur_brut_mm,
        profil_mm: 0.0,
    }
}

/// Combinaison de pots (5 / 2,5 / 1 L) de volume minimal couvrant `litres`.
/// Renvoie (nb de 5 L, nb de 2,5 L, nb de 1 L, volume total en L).
pub fn pots_min(litres: f32) -> (u32, u32, u32, f32) {
    let mut meilleur = (0, 0, 0, f32::MAX);
    let mut nb_pots_best = u32::MAX;
    let max5 = (litres / 5.0).ceil() as u32 + 1;
    for n5 in 0..=max5 {
        for n25 in 0..=2u32 {
            for n1 in 0..=4u32 {
                let vol = 5.0 * n5 as f32 + 2.5 * n25 as f32 + n1 as f32;
                if vol + 1e-4 < litres {
                    continue;
                }
                let nb = n5 + n25 + n1;
                if vol < meilleur.3 - 1e-4 || ((vol - meilleur.3).abs() < 1e-4 && nb < nb_pots_best) {
                    meilleur = (n5, n25, n1, vol);
                    nb_pots_best = nb;
                }
            }
        }
    }
    meilleur
}

fn texte_pots(nom: &str, litres: f32, pots: (u32, u32, u32, f32), prix_l: f32) -> String {
    let mut v = Vec::new();
    if pots.0 > 0 {
        v.push(format!("{} x 5 L", pots.0));
    }
    if pots.1 > 0 {
        v.push(format!("{} x 2,5 L", pots.1));
    }
    if pots.2 > 0 {
        v.push(format!("{} x 1 L", pots.2));
    }
    format!(
        "{nom} : besoin {litres:.2} L -> {} ({:.1} L, {:.2} €)",
        v.join(" + "),
        pots.3,
        pots.3 * prix_l
    )
}


pub fn calculer(se: &SousEnsemble, p: &Preferences) -> Calcul {
    let mut c = Calcul::default();
    let jeu_ext = se.jeu_exterieur_mm.unwrap_or(p.jeu_exterieur_mm);
    let jeu_bat = se.jeu_battement_mm.unwrap_or(p.jeu_battement_mm);
    let visible = se
        .largeur_lame_visible_mm
        .unwrap_or(p.largeur_lame_visible_mm)
        .max(10.0);
    let hum_bois = se.humidite_pct.unwrap_or(p.humidite_defaut_pct);
    c.jeu_exterieur = jeu_ext;
    c.jeu_battement = jeu_bat;
    c.largeur_lame = visible;

    if se.type_volet == TypeVolet::Persienne {
        c.erreur = Some("Persienne : calcul pas encore disponible.".into());
        return c;
    }

    let n = se.vantaux.nb();
    let nf = n as f32;
    let w_dispo = se.largeur_mm - 2.0 * jeu_ext - (nf - 1.0) * jeu_bat;
    let h_vant = se.hauteur_mm - 2.0 * jeu_ext;
    if w_dispo <= 0.0 || h_vant <= 0.0 {
        c.erreur = Some("Dimensions trop petites par rapport aux jeux.".into());
        return c;
    }
    let w_vant = w_dispo / nf;
    c.hauteur_vantail = h_vant;
    c.provencal = se.type_volet == TypeVolet::Provencal;
    c.mi_bois = se.vantaux.battement() && se.battement == Battement::MiBois;
    c.rapporte = se.vantaux.battement() && se.battement == Battement::Rapporte;
    let rec = p.recouvrement_mi_bois_mm;
    // Emboîture : uniquement pour les volets à lames (clef)
    c.emboiture = se.emboiture && !c.provencal;
    let emb = if c.emboiture { p.largeur_emboiture_mm } else { 0.0 };
    c.emboiture_mm = emb;
    c.largeur_couvre_joint = p.largeur_couvre_joint_mm;
    let ep = se.epaisseur_mm;
    // Provençaux : deux couches de lames croisées, chacune de la moitié de l'épaisseur
    let couche = if c.provencal { ep / 2.0 } else { ep };
    let lg = p.languette_mm;
    let bois = p.bois_info(se.essence);

    // --- Humidité et dilatation ---
    // Chaque lame gonfle des deux côtés (moitié par chant) : un joint reçoit la
    // moitié de chacune des deux lames voisines, soit la dilatation d'une lame.
    c.humidite_moyenne = (hum_bois + p.humidite_atelier[se.saison.index()]) / 2.0;
    let delta = (p.humidite_service_max_pct - c.humidite_moyenne).max(0.0);
    c.dilatation_mm = visible * bois.coef_dilatation / 100.0 * delta;
    c.jeu_entre_lames = c.dilatation_mm.max(p.jeu_inter_lame_mm);
    let jeu_l = c.jeu_entre_lames;

    // --- Vantaux et lames (le jeu entre lames compte dans la largeur) ---
    for k in 0..n {
        c.vantaux.push(VantailCalc {
            x0_mm: jeu_ext + k as f32 * (w_vant + jeu_bat),
            largeur_mm: w_vant,
            // cellule = lame visible + jeu ; la somme des cellules = largeur du vantail
            lames: repartir(w_vant, visible + jeu_l),
            lames_h: if c.provencal {
                repartir(h_vant, visible + jeu_l)
            } else {
                Vec::new()
            },
            charniere_gauche: n == 1 || ((k as f32 + 0.5) < nf / 2.0),
        });
    }
    c.nb_lames = c
        .vantaux
        .iter()
        .map(|v| v.lames.len() + v.lames_h.len())
        .sum();

    // --- Pièces (débit) ---
    let lang_vert = if c.provencal { lg } else { p.languette_double_mm };
    // périmètre supplémentaire des profils (faces de la languette et de la rainure)
    let profil_lame = if c.provencal { 4.0 * lg } else { 8.0 * lg };
    // lames verticales : avec emboîture, elles s'arrêtent sous l'emboîture + languette
    let long_vert = if c.emboiture { h_vant - emb + lg } else { h_vant };
    for (k, v) in c.vantaux.iter().enumerate() {
        let jl = c.mi_bois && k > 0;
        let jr = c.mi_bois && k + 1 < n;
        let extra = (if jl { rec } else { 0.0 }) + (if jr { rec } else { 0.0 });

        let mut groupes: Vec<(f32, usize)> = Vec::new();
        let corps_v = corps(&v.lames, jeu_l);
        for (i, vis) in corps_v.iter().enumerate() {
            let mut l = vis + lang_vert;
            if i == 0 && jl {
                l += rec;
            }
            if i + 1 == corps_v.len() && jr {
                l += rec;
            }
            match groupes.iter_mut().find(|g| (g.0 - l).abs() < 0.05) {
                Some(g) => g.1 += 1,
                None => groupes.push((l, 1)),
            }
        }
        let nom = if c.provencal { "lames verticales" } else { "lames" };
        for (l, nb) in groupes {
            c.pieces.push(
                piece(Some(k), format!("Vantail {} - {}", k + 1, nom), nb, l, couche, long_vert, p)
                    .avec_profil(profil_lame),
            );
        }

        if c.provencal {
            let mut gh: Vec<(f32, usize)> = Vec::new();
            for vis in corps(&v.lames_h, jeu_l) {
                let l = vis + lg;
                match gh.iter_mut().find(|g| (g.0 - l).abs() < 0.05) {
                    Some(g) => g.1 += 1,
                    None => gh.push((l, 1)),
                }
            }
            for (l, nb) in gh {
                c.pieces.push(
                    piece(
                        Some(k),
                        format!("Vantail {} - lames horizontales", k + 1),
                        nb,
                        l,
                        couche,
                        w_vant + extra,
                        p,
                    )
                    .avec_profil(profil_lame),
                );
            }
        }

        // emboîture : une lame horizontale en haut, rainurée pour recevoir les languettes
        if c.emboiture {
            c.pieces.push(
                piece(
                    Some(k),
                    format!("Vantail {} - emboîture (rainurée)", k + 1),
                    1,
                    emb,
                    ep,
                    w_vant + extra,
                    p,
                )
                .avec_profil(2.0 * lg),
            );
        }
    }
    if c.rapporte && n >= 2 {
        c.pieces.push(piece(
            None,
            "Couvre-joint rapporté".into(),
            n - 1,
            p.largeur_couvre_joint_mm,
            ep / 2.0,
            h_vant,
            p,
        ));
    }

    // --- Surface, volumes, poids (total et par vantail) ---
    let w = se.largeur_mm / 1000.0;
    let h = se.hauteur_mm / 1000.0;
    let cint = se.cintre_effectif() / 1000.0;
    c.surface_m2 = w * (h - cint) + w * cint * 2.0 / 3.0;
    let ratio_cintre = if w * h > 0.0 { c.surface_m2 / (w * h) } else { 1.0 };
    c.volume_fini_m3 = c.pieces.iter().map(|x| x.volume_fini_m3()).sum::<f32>() * ratio_cintre;
    c.poids_kg = c.volume_fini_m3 * bois.densite_kg_m3;
    for k in 0..n {
        let vol = c
            .pieces
            .iter()
            .filter(|x| x.vantail == Some(k))
            .map(|x| x.volume_fini_m3())
            .sum::<f32>()
            * ratio_cintre;
        c.par_vantail.push(StatsVantail {
            surface_m2: w_vant * h_vant / 1e6 * ratio_cintre,
            volume_fini_m3: vol,
            poids_kg: vol * bois.densite_kg_m3,
        });
    }
    c.volume_brut_m3 = c.pieces.iter().map(|x| x.volume_brut_m3()).sum();
    c.volume_commande_m3 = c.volume_brut_m3 * (1.0 + p.perte_brut_pct / 100.0);
    c.cout_bois = c.volume_commande_m3 * bois.prix_m3;
    if bois.prix_m3 <= 0.0 {
        c.avertissements
            .push(format!("Prix du bois non renseigné pour {} (Édition > Préférences).", se.essence.label()));
    }

    // --- Quincaillerie ---
    c.nb_gonds_par_vantail = if se.hauteur_mm < p.seuil_hauteur_gonds_mm {
        p.gonds_sous_seuil
    } else {
        p.gonds_au_dessus
    };
    let gv = c.nb_gonds_par_vantail;
    c.nb_pentures = if se.pentures { gv * n as u32 } else { 0 };
    c.nb_gonds = if se.pose_gond == PoseGond::Neuf { gv * n as u32 } else { 0 };
    c.nb_arrets = if se.arret { n as u32 } else { 0 };
    c.nb_battements = if se.vantaux.battement() { n as u32 - 1 } else { 0 };
    c.nb_espagnolettes = if se.espagnolette { (n as u32).div_ceil(2) } else { 0 };
    c.cout_quincaillerie = p.prix_penture * c.nb_pentures as f32
        + p.prix_gond * c.nb_gonds as f32
        + p.prix_espagnolette * c.nb_espagnolettes as f32
        + p.prix_arret * c.nb_arrets as f32
        + p.prix_battement * c.nb_battements as f32;

    // --- Finition ---
    // Après assemblage : 2 faces + chants extérieurs de chaque vantail (plusieurs couches).
    c.surface_peinture_m2 = c
        .vantaux
        .iter()
        .map(|v| 2.0 * v.largeur_mm * h_vant / 1e6 * ratio_cintre + 2.0 * (v.largeur_mm + h_vant) * ep / 1e6)
        .sum();
    // Avant assemblage : languettes et rainures des lames, une seule couche.
    c.surface_prepeint_m2 = c.pieces.iter().map(|x| x.surface_languettes_m2()).sum();
    let (couches, prix_litre, nom_produit) = match se.finition {
        Finition::Aucune => (0, 0.0, ""),
        Finition::Lasure => (p.couches_finition, p.prix_lasure_litre, "Lasure"),
        Finition::PeintureMicroporeuse => (p.couches_finition, p.prix_peinture_litre, "Peinture microporeuse"),
    };
    let xylo = couches > 0 && matches!(se.essence, Essence::Chataignier | Essence::Exotique);
    let rend = p.rendement_m2_litre.max(0.1);
    let (s_f, s_p) = (c.surface_peinture_m2, c.surface_prepeint_m2);
    if couches > 0 {
        let litres = (s_f * couches as f32 + s_p) / rend;
        let pots = pots_min(litres);
        c.cout_finition += pots.3 * prix_litre;
        c.finition_detail.push(texte_pots(
            &format!("{nom_produit} ({couches} couches sur faces et chants + 1 couche sur languettes)"),
            litres,
            pots,
            prix_litre,
        ));
    }
    if xylo {
        let litres = (s_f + s_p) / rend;
        let pots = pots_min(litres);
        c.cout_finition += pots.3 * p.prix_xyloprim_litre;
        c.finition_detail
            .push(texte_pots("Xyloprim (1 couche)", litres, pots, p.prix_xyloprim_litre));
    }

    // --- Temps de fabrication (heures), pose comptée à part ---
    let nl = c.nb_lames as f32;
    let mut t: Vec<(String, f32)> = Vec::new();
    t.push(("Débit".into(), p.temps_debit_h_m3 * c.volume_commande_m3));
    t.push(("Dégauchissage".into(), p.temps_degau_h_m3 * c.volume_brut_m3));
    t.push(("Rabotage".into(), p.temps_rabot_h_m3 * c.volume_brut_m3));
    let passe = p.temps_passe_lame_min / 60.0 * nl;
    if c.provencal {
        t.push(("Réglage toupie (rainure)".into(), p.temps_reglage_toupie_h));
        t.push(("Rainurage".into(), passe));
        t.push(("Réglage toupie (languette)".into(), p.temps_reglage_toupie_h));
        t.push(("Languettes".into(), passe));
        t.push(("Clouage".into(), p.temps_clouage_min_m2 / 60.0 * c.surface_m2));
    } else {
        t.push(("Réglage toupie".into(), p.temps_reglage_toupie_h));
        t.push(("Passe parement".into(), passe));
        t.push(("Passe contre-parement".into(), passe));
    }
    if c.emboiture {
        t.push(("Rainure des emboîtures".into(), p.temps_passe_lame_min / 60.0 * nf));
        t.push((
            "Languettes d'emboîture (toupie ou défonceuse)".into(),
            p.temps_languette_emboiture_min / 60.0 * nf,
        ));
    }
    let prep_nett = p.peinture_preparation_min + p.peinture_nettoyage_min;
    if couches > 0 {
        t.push((
            "Peinture des languettes (1 couche, avant assemblage)".into(),
            (prep_nett + p.peinture_min_m2 * s_p) / 60.0,
        ));
    }
    t.push(("Assemblage".into(), p.assemblage_min_lame / 60.0 * nl));
    t.push(("Ponçage".into(), p.temps_poncage_min_m2 / 60.0 * s_f));
    if xylo {
        t.push((
            "Xyloprim (1 couche)".into(),
            (prep_nett + p.peinture_min_m2 * (s_f + s_p)) / 60.0,
        ));
    }
    if couches > 0 {
        t.push((
            format!("Finition ({couches} couches)"),
            couches as f32 * (prep_nett + p.peinture_min_m2 * s_f) / 60.0,
        ));
    }
    c.heures = t.iter().map(|x| x.1).sum();
    c.temps = t;
    c.cout_main_oeuvre = c.heures * p.taux_horaire;
    c.heures_pose = p.pose_h_vantail * nf;
    c.cout_pose = c.heures_pose * p.taux_horaire;
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repartition_exacte() {
        assert_eq!(repartir(400.0, 80.0).len(), 5);
    }

    #[test]
    fn repartition_avec_reste() {
        let v = repartir(430.0, 80.0);
        assert_eq!(v.len(), 6);
        assert!((v.iter().sum::<f32>() - 430.0).abs() < 0.01);
        assert!((v[0] - v[5]).abs() < 0.01);
    }

    #[test]
    fn corps_et_jeu() {
        // cellules de 82 = lame de 80 + jeu de 2 ; la somme des corps + jeux = longueur
        let cellules = repartir(400.0, 82.0);
        let corps = corps(&cellules, 2.0);
        let total: f32 = corps.iter().sum::<f32>() + 2.0 * (corps.len() as f32 - 1.0);
        assert!((total - 400.0).abs() < 0.01);
    }

    #[test]
    fn pots() {
        assert_eq!(pots_min(0.8).3, 1.0);
        assert_eq!(pots_min(3.0).3, 3.0);
        assert_eq!(pots_min(4.9).3, 5.0);
    }
}
