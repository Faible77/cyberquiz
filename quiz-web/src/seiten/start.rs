//! Startseite: Stufen mit Fortschritt, Runde starten, Werkstatt, Lernstand sichern.

use leptos::prelude::*;
use quiz_kern::freischaltung::{fortschritt, offene_stufe};

use crate::app::{Seite, Zustand};
use crate::speicher::{ist_hell, setze_hell};

/// Die Namen der Stufen laut Entwurf. Angezeigt werden nur Stufen, die schon Fragen haben.
pub fn stufen_titel(stufe: u8) -> &'static str {
    match stufe {
        1 => "Grundlagen",
        2 => "Alltag im Netz",
        3 => "Wie das Netz funktioniert",
        4 => "Technik dahinter",
        5 => "Angriffe und Abwehr",
        6 => "Wie Bitcoin Core gebaut ist",
        _ => "",
    }
}

#[component]
pub fn Start() -> impl IntoView {
    let z = expect_context::<Zustand>();
    let hell = RwSignal::new(ist_hell());
    let umschalten = move |_| {
        let neu = !hell.get_untracked();
        setze_hell(neu);
        hell.set(neu);
    };

    // (Stufe, offen?, gelernt, gesamt) für jede Stufe mit Fragen. Wird neu berechnet,
    // wenn sich der Lernstand ändert, weil `z.stand.with` ihn liest.
    let stufen = move || {
        z.stand.with(|stand| {
            z.fragen.with_value(|fragen| {
                let offen = offene_stufe(fragen, stand);
                let hoechste = fragen.iter().map(|frage| frage.stufe).max().unwrap_or(1);
                (1..=hoechste)
                    .map(|stufe| {
                        let (gelernt, gesamt) = fortschritt(fragen, stand, stufe);
                        (stufe, stufe <= offen, gelernt, gesamt)
                    })
                    .collect::<Vec<_>>()
            })
        })
    };

    view! {
        <h1>"Cyberquiz"</h1>
        <p class="unterzeile">"Computer, Netzwerk, Sicherheit: von den Grundlagen aufwärts."</p>
        <ul class="stufen">
            {move || {
                stufen()
                    .into_iter()
                    .map(|(stufe, offen, gelernt, gesamt)| {
                        let prozent = if gesamt > 0 { gelernt * 100 / gesamt } else { 0 };
                        let rechts = if offen { format!("{gelernt} / {gesamt} sicher") } else { "🔒 gesperrt".into() };
                        view! {
                            <li class=if offen { "stufe" } else { "stufe gesperrt" }>
                                <div class="stufe-kopf">
                                    <span>{format!("Stufe {stufe} · {}", stufen_titel(stufe))}</span>
                                    <span class="klein">{rechts}</span>
                                </div>
                                <div class="balken">
                                    <div class="balken-fuellung" style=format!("width: {prozent}%")></div>
                                </div>
                            </li>
                        }
                    })
                    .collect_view()
            }}
        </ul>
        <p class="klein">"„Sicher“ heißt: an zwei verschiedenen Tagen richtig. Bei 80 % öffnet sich die nächste Stufe."</p>
        <button class="haupt" on:click=move |_| z.starte_runde()>"Runde starten"</button>
        <nav class="unten">
            <button class="link" on:click=move |_| z.seite.set(Seite::Werkstatt(None))>"Werkstatt"</button>
            <button class="link" on:click=move |_| z.seite.set(Seite::Sichern)>"Lernstand sichern"</button>
        </nav>
        <nav class="unten">
            <button class="link" on:click=umschalten>{move || if hell.get() { "🌙 Dunkel" } else { "☀️ Hell" }}</button>
        </nav>
    }
}
