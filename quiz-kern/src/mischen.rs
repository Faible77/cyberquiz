//! Reihenfolgen mischen, damit man Inhalte lernt und nicht Positionen.
//!
//! Der Zufall kommt von außen als Startwert (`seed`): Im Browser ist das eine
//! Zufallszahl, im Test eine feste Zahl. So sind Tests immer gleich.

/// Mischt die Liste an Ort und Stelle (Fisher-Yates-Verfahren).
/// `&mut [T]` heißt: eine veränderbare Leihgabe einer Liste mit Elementen beliebigen Typs `T`.
pub fn mische<T>(liste: &mut [T], seed: u64) {
    // Zuerst den Startwert gründlich verrühren (SplitMix64). Startwerte aus dem
    // Browser haben unten lauter Null-Bits; ohne diesen Schritt landete die
    // erste Option immer ganz hinten (Fehler, gefunden im Browser-Test).
    let mut gemischt = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    gemischt = (gemischt ^ (gemischt >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    gemischt = (gemischt ^ (gemischt >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    gemischt ^= gemischt >> 31;
    // xorshift64: ein winziger Zufallsgenerator. Für ein Quiz reicht das völlig,
    // für Kryptografie wäre er viel zu schwach. Er darf nie bei 0 starten.
    let mut zustand = if gemischt == 0 { 1 } else { gemischt };
    let mut naechste = || {
        zustand ^= zustand << 13;
        zustand ^= zustand >> 7;
        zustand ^= zustand << 17;
        zustand
    };
    // Von hinten nach vorn: Jede Position tauscht mit einer zufälligen davor (oder sich selbst).
    for i in (1..liste.len()).rev() {
        let j = (naechste() % (i as u64 + 1)) as usize;
        liste.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mische_ist_deterministisch_und_vollstaendig() {
        let original: Vec<u32> = (0..20).collect();
        let mut a = original.clone();
        let mut b = original.clone();
        mische(&mut a, 42);
        mische(&mut b, 42);
        assert_eq!(a, b, "gleicher Seed → gleiche Reihenfolge");
        assert_ne!(a, original, "es wurde tatsächlich gemischt");
        let mut sortiert = a.clone();
        sortiert.sort();
        assert_eq!(sortiert, original, "nichts verloren, nichts doppelt");
    }

    /// Startwerte aus dem Browser (Kommazahl × 2⁶⁴) haben unten immer 11 Null-Bits.
    /// Trotzdem muss jede Position etwa gleich oft vorkommen.
    #[test]
    fn verteilung_auch_bei_schwachen_startwerten() {
        let mut zaehler = [0u32; 4];
        for k in 1..=4000u64 {
            let mut liste = [0, 1, 2, 3];
            mische(&mut liste, k.wrapping_mul(0x9E37_79B9) << 11);
            let position = liste.iter().position(|&x| x == 0).unwrap();
            zaehler[position] += 1;
        }
        for anzahl in zaehler {
            assert!((800..=1200).contains(&anzahl), "ungleich verteilt: {zaehler:?}");
        }
    }

    #[test]
    fn seed_null_funktioniert() {
        let mut v = vec![1, 2, 3, 4, 5];
        mische(&mut v, 0);
        v.sort();
        assert_eq!(v, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn leer_und_einzeln() {
        let mut leer: Vec<u8> = vec![];
        mische(&mut leer, 7);
        let mut eins = vec![9];
        mische(&mut eins, 7);
        assert_eq!(eins, vec![9]);
    }
}
