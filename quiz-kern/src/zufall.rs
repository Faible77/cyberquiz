//! Der Zufallsgenerator des Quiz, ein winziger Baustein für alles Zufällige.
//!
//! Der Zufall kommt von außen als Startwert (`seed`): Im Browser ist das eine
//! Zufallszahl, im Test eine feste Zahl. So sind Tests immer gleich.

/// Ein Zufallsgenerator. `Zufall` merkt sich nur eine einzige Zahl (`zustand`);
/// jeder Aufruf von `naechste` verändert sie, deshalb braucht er `&mut self`
/// (eine veränderbare Leihgabe).
pub struct Zufall {
    zustand: u64,
}

impl Zufall {
    /// Startet den Generator mit einem Startwert.
    pub fn neu(seed: u64) -> Zufall {
        // Zuerst den Startwert gründlich verrühren (SplitMix64). Startwerte aus dem
        // Browser haben unten lauter Null-Bits; ohne diesen Schritt landete die
        // erste Option immer ganz hinten (Fehler, gefunden im Browser-Test).
        let mut gemischt = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        gemischt = (gemischt ^ (gemischt >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        gemischt = (gemischt ^ (gemischt >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        gemischt ^= gemischt >> 31;
        // Der Zustand darf nie 0 sein, sonst bliebe xorshift für immer bei 0.
        Zufall { zustand: if gemischt == 0 { 1 } else { gemischt } }
    }

    /// Die nächste Zufallszahl (xorshift64): ein winziger Generator. Für ein Quiz
    /// reicht das völlig, für Kryptografie wäre er viel zu schwach.
    pub fn naechste(&mut self) -> u64 {
        self.zustand ^= self.zustand << 13;
        self.zustand ^= self.zustand >> 7;
        self.zustand ^= self.zustand << 17;
        self.zustand
    }

    /// Eine Zahl von `von` bis `bis`, beide eingeschlossen (`von <= bis`).
    /// Ist `von > bis`, bricht ein Debug-Build (also `cargo test`) mit einer Meldung ab.
    pub fn zwischen(&mut self, von: u64, bis: u64) -> u64 {
        debug_assert!(von <= bis, "zwischen({von}, {bis}): von muss <= bis sein");
        // Modulo macht kleine Zahlen minimal häufiger als große. Bei so kleinen
        // Bereichen und 64 Bit ist der Unterschied für ein Quiz nicht messbar.
        von + self.naechste() % (bis - von + 1)
    }
}

/// Leitet aus einem Startwert einen unabhängigen neuen ab, zum Beispiel einen
/// pro Posten einer Aufgabe: gleiche Eingabe, gleiche Ausgabe.
pub fn ableiten(seed: u64, nummer: u64) -> u64 {
    Zufall::neu(seed ^ nummer.wrapping_mul(0x9E37_79B9_7F4A_7C15)).naechste()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gleicher_seed_gleiche_folge() {
        let mut a = Zufall::neu(42);
        let mut b = Zufall::neu(42);
        for _ in 0..50 {
            assert_eq!(a.naechste(), b.naechste());
        }
    }

    #[test]
    fn zwischen_bleibt_im_bereich() {
        let mut z = Zufall::neu(1);
        let mut gesehen = [false; 5];
        for _ in 0..10_000 {
            let w = z.zwischen(3, 7);
            assert!((3..=7).contains(&w), "außerhalb: {w}");
            gesehen[(w - 3) as usize] = true;
        }
        assert!(gesehen.iter().all(|&g| g), "nicht jeder Wert kam vor: {gesehen:?}");
    }

    #[test]
    fn zwischen_gleichverteilt_bei_schwachen_seeds() {
        let mut zaehler = [0u32; 4];
        for k in 1..=4000u64 {
            let mut z = Zufall::neu(k.wrapping_mul(0x9E37_79B9) << 11);
            zaehler[z.zwischen(0, 3) as usize] += 1;
        }
        for anzahl in zaehler {
            assert!((800..=1200).contains(&anzahl), "ungleich verteilt: {zaehler:?}");
        }
    }

    #[test]
    fn ableiten_gibt_verschiedene_seeds() {
        for s in 0..100u64 {
            assert_ne!(ableiten(s, 0), ableiten(s, 1));
        }
    }
}
