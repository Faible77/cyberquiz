//! Startseite: Raster aus Themen und Graden, Runde starten, Werkstatt, Lernstand sichern.

use leptos::prelude::*;
use quiz_kern::freischaltung::{fortschritt, ist_offen};
use quiz_kern::raster::{Grad, Thema};

use crate::app::{Seite, Zustand};
use crate::speicher::{ist_hell, setze_hell};

#[component]
pub fn Start() -> impl IntoView {
    let z = expect_context::<Zustand>();
    let hell = RwSignal::new(ist_hell());
    let umschalten = move |_| {
        let neu = !hell.get_untracked();
        setze_hell(neu);
        hell.set(neu);
    };

    // Eine Zeile pro Thema, darin drei Zellen. Läuft neu, wenn sich der Lernstand ändert.
    let zeilen = move || {
        z.stand.with(|stand| {
            z.fragen.with_value(|fragen| {
                Thema::ALLE
                    .iter()
                    .map(|&thema| {
                        let zellen = Grad::ALLE
                            .iter()
                            .map(|&grad| {
                                let (gelernt, gesamt) = fortschritt(fragen, stand, thema, grad);
                                (grad, ist_offen(fragen, stand, thema, grad), gelernt, gesamt)
                            })
                            .collect::<Vec<_>>();
                        (thema, zellen)
                    })
                    .collect::<Vec<_>>()
            })
        })
    };

    view! {
        <h1>"Cyberquiz"</h1>
        <p class="unterzeile">"Fünf Themen, jedes von Basic bis Expert."</p>
        <button class="haupt" on:click=move |_| z.starte_runde()>"Runde starten"</button>
        <div class="raster">
            <div class="raster-kopf">
                <span></span>
                {Grad::ALLE.iter().map(|grad| view! { <span>{grad.titel()}</span> }).collect_view()}
            </div>
            {move || {
                zeilen()
                    .into_iter()
                    .map(|(thema, zellen)| {
                        view! {
                            <div class="raster-zeile">
                                <span class="raster-thema">{thema.titel()}</span>
                                {zellen
                                    .into_iter()
                                    .map(|(_, offen, gelernt, gesamt)| {
                                        if gesamt == 0 {
                                            view! { <span class="zelle leer">"–"</span> }.into_any()
                                        } else if !offen {
                                            view! { <span class="zelle gesperrt">"🔒"</span> }.into_any()
                                        } else {
                                            let prozent = gelernt * 100 / gesamt;
                                            view! {
                                                <span class="zelle">
                                                    <span class="balken">
                                                        <span class="balken-fuellung" style=format!("width: {prozent}%")></span>
                                                    </span>
                                                    <span class="klein">{format!("{gelernt}/{gesamt}")}</span>
                                                </span>
                                            }
                                            .into_any()
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                    })
                    .collect_view()
            }}
        </div>
        <p class="klein">"Der Balken zählt Fragen, die du zuletzt richtig hattest. Bei 80 % öffnet sich der nächste Grad des Themas."</p>
        <nav class="unten">
            <button class="link" on:click=move |_| z.seite.set(Seite::Werkstatt(None))>"Werkstatt"</button>
            <button class="link" on:click=move |_| z.seite.set(Seite::Sichern)>"Lernstand sichern"</button>
        </nav>
        <nav class="unten">
            <button class="link" on:click=umschalten>{move || if hell.get() { "🌙 Dunkel" } else { "☀️ Hell" }}</button>
        </nav>
    }
}
