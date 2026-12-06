//! Archive ZIP minimale, sans compression (méthode « stored »). Suffisante pour
//! un document OpenDocument, dont le fichier `mimetype` doit être le premier et
//! ne pas être compressé.

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let masque = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & masque);
        }
    }
    !crc
}

/// Date au format DOS (année depuis 1980, mois, jour).
fn date_dos((a, m, j): (i32, u32, u32)) -> u16 {
    ((((a - 1980).clamp(0, 127) as u32) << 9) | (m << 5) | j) as u16
}

/// Construit l'archive ; les fichiers sont écrits dans l'ordre donné.
pub fn archive(fichiers: &[(&str, &[u8])], date: (i32, u32, u32)) -> Vec<u8> {
    let date = date_dos(date);
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    for (nom, data) in fichiers {
        let crc = crc32(data);
        let taille = data.len() as u32;
        let offset = out.len() as u32;
        let nom = nom.as_bytes();

        // en-tête local
        out.extend(0x0403_4b50u32.to_le_bytes());
        out.extend(20u16.to_le_bytes()); // version nécessaire
        out.extend(0x0800u16.to_le_bytes()); // noms en UTF-8
        out.extend(0u16.to_le_bytes()); // sans compression
        out.extend(0u16.to_le_bytes()); // heure
        out.extend(date.to_le_bytes());
        out.extend(crc.to_le_bytes());
        out.extend(taille.to_le_bytes());
        out.extend(taille.to_le_bytes());
        out.extend((nom.len() as u16).to_le_bytes());
        out.extend(0u16.to_le_bytes()); // champ extra
        out.extend_from_slice(nom);
        out.extend_from_slice(data);

        // entrée du répertoire central
        central.extend(0x0201_4b50u32.to_le_bytes());
        central.extend(20u16.to_le_bytes()); // créé par
        central.extend(20u16.to_le_bytes()); // version nécessaire
        central.extend(0x0800u16.to_le_bytes());
        central.extend(0u16.to_le_bytes());
        central.extend(0u16.to_le_bytes());
        central.extend(date.to_le_bytes());
        central.extend(crc.to_le_bytes());
        central.extend(taille.to_le_bytes());
        central.extend(taille.to_le_bytes());
        central.extend((nom.len() as u16).to_le_bytes());
        central.extend(0u16.to_le_bytes()); // extra
        central.extend(0u16.to_le_bytes()); // commentaire
        central.extend(0u16.to_le_bytes()); // disque
        central.extend(0u16.to_le_bytes()); // attributs internes
        central.extend(0u32.to_le_bytes()); // attributs externes
        central.extend(offset.to_le_bytes());
        central.extend_from_slice(nom);
    }
    let debut_central = out.len() as u32;
    let taille_central = central.len() as u32;
    let n = fichiers.len() as u16;
    out.extend(central);
    // fin du répertoire central
    out.extend(0x0605_4b50u32.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend(n.to_le_bytes());
    out.extend(n.to_le_bytes());
    out.extend(taille_central.to_le_bytes());
    out.extend(debut_central.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_reference() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn mimetype_en_premier() {
        let z = archive(&[("mimetype", b"abc"), ("a.xml", b"<a/>")], (2026, 12, 6));
        assert_eq!(&z[0..4], b"PK\x03\x04");
        assert_eq!(&z[30..38], b"mimetype");
        assert_eq!(&z[38..41], b"abc");
    }
}
