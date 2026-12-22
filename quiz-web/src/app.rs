//! Der gemeinsame Zustand der App und die Umschaltung zwischen den Seiten.

use std::sync::atomic::{AtomicBool, Ordering};

use leptos::prelude::*;
use quiz_kern::frage::{Antwort, Frage};
use quiz_kern::fragen::alle_fragen;
use quiz_kern::lernstand::Lernstand;
use quiz_kern::runde::{Runde, stelle_runde_zusammen};

use crate::aufgaben::zufall;
use crate::seiten::runde::RundeSeite;
use crate::seiten::sichern::Sichern;
use crate::seiten::start::Start;
use crate::seiten::werkstatt::Werkstatt;
use crate::seiten::zusammenfassung::Zusammenfassung;
use crate::speicher::{heute, lade_lernstand, speichere_lernstand};

/// Welche Seite gerade zu sehen ist. Statt Adressen (Routing) gibt es nur dieses
/// eine Signal. So kann es unter GitHub Pages keine Pfadprobleme geben.
#[derive(Debug, Clone, PartialEq)]
pub enum Seite {
    Start,
    Runde,
    Zusammenfassung,
    /// `Some(id)` öffnet eine Darstellung direkt, `None` zeigt die Liste.
    Werkstatt(Option<String>),
    Sichern,
}

/// Eine laufende Runde. `heute` wird beim Start festgehalten, damit eine Runde
/// über Mitternacht nicht durcheinanderkommt.
#[derive(Debug, Clone)]
pub struct LaufendeRunde {
    pub runde: Runde,
    pub heute: u32,
}

/// Alles, was mehrere Seiten brauchen. Signale sind in Leptos „beobachtbare Werte“:
/// Ändert sich einer, zeichnen sich genau die Teile neu, die ihn lesen.
/// `Copy` geht, weil ein Signal nur ein kleiner Verweis auf den eigentlichen Wert ist.
#[derive(Clone, Copy)]
pub struct Zustand {
    pub seite: RwSignal<Seite>,
    pub stand: RwSignal<Lernstand>,
    pub hinweis: RwSignal<Option<String>>,
    /// Die Fragen ändern sich nie, deshalb kein Signal, sondern ein fester Speicherplatz.
    pub fragen: StoredValue<Vec<Frage>>,
    pub runde: RwSignal<Option<LaufendeRunde>>,
    /// Die Antwort auf die aktuelle Frage, solange die Rückmeldung zu sehen ist.
    pub antwort: RwSignal<Option<(Antwort, bool)>>,
}

impl Zustand {
    /// Speichert den Lernstand. Klappt das nicht (etwa im privaten Modus), kommt die
    /// Warnung nur einmal pro Sitzung, nicht nach jeder Antwort neu.
    pub fn speichern(&self) {
        static GEWARNT: AtomicBool = AtomicBool::new(false);
        let ok = self.stand.with_untracked(speichere_lernstand);
        if !ok && !GEWARNT.swap(true, Ordering::Relaxed) && self.hinweis.with_untracked(Option::is_none) {
            self.hinweis.set(Some("Der Lernstand konnte nicht gespeichert werden.".into()));
        }
    }

    pub fn frage(&self, id: &str) -> Option<Frage> {
        self.fragen.with_value(|fragen| fragen.iter().find(|frage| frage.id == id).cloned())
    }

    pub fn starte_runde(&self) {
        let heute = heute();
        // Zwei getrennte Zufallswerte: einer für die Auswahl, einer für die Zahlen der
        // Rechenfragen. Mit einem gemeinsamen Wert würden beide zusammenhängen.
        let auswahl_seed = zufall();
        let posten_seed = zufall();
        let ids = self.fragen.with_value(|fragen| {
            self.stand.with_untracked(|stand| stelle_runde_zusammen(fragen, stand, heute, auswahl_seed))
        });
        self.antwort.set(None);
        self.runde.set(Some(LaufendeRunde { runde: Runde::neu(ids, posten_seed), heute }));
        self.seite.set(Seite::Runde);
    }

    pub fn zur_uebersicht(&self) {
        self.runde.set(None);
        self.antwort.set(None);
        self.seite.set(Seite::Start);
    }
}

#[component]
pub fn App() -> impl IntoView {
    let (stand, hinweis) = lade_lernstand();
    let zustand = Zustand {
        seite: RwSignal::new(Seite::Start),
        stand: RwSignal::new(stand),
        hinweis: RwSignal::new(hinweis),
        fragen: StoredValue::new(alle_fragen()),
        runde: RwSignal::new(None),
        antwort: RwSignal::new(None),
    };
    // Für alle Unterkomponenten erreichbar machen (mit `expect_context::<Zustand>()`).
    provide_context(zustand);

    view! {
        <main class="app">
            {move || {
                zustand.hinweis.get().map(|text| {
                    view! {
                        <div class="hinweis">
                            <p>{text}</p>
                            <button class="link" on:click=move |_| zustand.hinweis.set(None)>"Verstanden"</button>
                        </div>
                    }
                })
            }}
            {move || match zustand.seite.get() {
                Seite::Start => view! { <Start/> }.into_any(),
                Seite::Runde => view! { <RundeSeite/> }.into_any(),
                Seite::Zusammenfassung => view! { <Zusammenfassung/> }.into_any(),
                Seite::Werkstatt(demo) => view! { <Werkstatt demo=demo/> }.into_any(),
                Seite::Sichern => view! { <Sichern/> }.into_any(),
            }}
        </main>
    }
}
