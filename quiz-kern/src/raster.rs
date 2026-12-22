//! Das Raster des Quiz: Themen und Schwierigkeitsgrade.

/// Ein Themengebiet. `derive` lässt Rust die üblichen Fähigkeiten automatisch
/// erzeugen (kopieren, vergleichen, als Schlüssel in Tabellen nutzen, sortieren).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Thema {
    Computer,
    Netzwerk,
    Cybersecurity,
    Kryptografie,
    BitcoinCore,
}

/// Ein Schwierigkeitsgrad. Die Reihenfolge der Einträge ist die Reihenfolge der Freischaltung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Grad {
    Basic,
    Advanced,
    Expert,
}

impl Thema {
    pub const ALLE: [Thema; 5] = [
        Thema::Computer,
        Thema::Netzwerk,
        Thema::Cybersecurity,
        Thema::Kryptografie,
        Thema::BitcoinCore,
    ];

    /// Der feste Name für Speicherstände und `id`s.
    pub fn kennung(self) -> &'static str {
        match self {
            Thema::Computer => "computer",
            Thema::Netzwerk => "netzwerk",
            Thema::Cybersecurity => "cybersecurity",
            Thema::Kryptografie => "kryptografie",
            Thema::BitcoinCore => "bitcoin-core",
        }
    }

    /// Der Name für die Anzeige.
    pub fn titel(self) -> &'static str {
        match self {
            Thema::Computer => "Computer",
            Thema::Netzwerk => "Netzwerk",
            Thema::Cybersecurity => "Cybersecurity",
            Thema::Kryptografie => "Kryptografie",
            Thema::BitcoinCore => "Bitcoin Core",
        }
    }

    /// Das Thema zu einer Kennung, oder `None` (kein Wert), wenn sie unbekannt ist.
    pub fn aus_kennung(kennung: &str) -> Option<Thema> {
        Thema::ALLE.into_iter().find(|t| t.kennung() == kennung)
    }
}

impl Grad {
    pub const ALLE: [Grad; 3] = [Grad::Basic, Grad::Advanced, Grad::Expert];

    pub fn kennung(self) -> &'static str {
        match self {
            Grad::Basic => "basic",
            Grad::Advanced => "advanced",
            Grad::Expert => "expert",
        }
    }

    pub fn titel(self) -> &'static str {
        match self {
            Grad::Basic => "Basic",
            Grad::Advanced => "Advanced",
            Grad::Expert => "Expert",
        }
    }

    /// Der Grad davor, der für die Freischaltung gelernt sein muss. Basic hat keinen.
    pub fn vorher(self) -> Option<Grad> {
        match self {
            Grad::Basic => None,
            Grad::Advanced => Some(Grad::Basic),
            Grad::Expert => Some(Grad::Advanced),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kennungen_rund() {
        for t in Thema::ALLE {
            assert_eq!(Thema::aus_kennung(t.kennung()), Some(t));
        }
        assert_eq!(Thema::aus_kennung("unbekannt"), None);
    }

    #[test]
    fn vorher() {
        assert_eq!(Grad::Basic.vorher(), None);
        assert_eq!(Grad::Advanced.vorher(), Some(Grad::Basic));
        assert_eq!(Grad::Expert.vorher(), Some(Grad::Advanced));
    }
}
