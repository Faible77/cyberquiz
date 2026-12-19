//! Aufgabentyp „Auswahl“: eine von vier Antworten antippen.

use leptos::prelude::*;
use quiz_kern::frage::Antwort;
use quiz_kern::mischen::mische;

use super::zufall;

#[component]
pub fn AuswahlAufgabe(optionen: Vec<String>, on_antwort: Callback<Antwort>) -> impl IntoView {
    // Gemischt wird nur die *Anzeige*. Jede Schaltfläche merkt sich ihren
    // Originalindex `i`, damit die Antwort sich auf die Datei bezieht.
    let mut reihenfolge: Vec<usize> = (0..optionen.len()).collect();
    mische(&mut reihenfolge, zufall());

    view! {
        <div class="optionen">
            {reihenfolge
                .into_iter()
                .map(|i| {
                    let text = optionen[i].clone();
                    view! {
                        <button class="option" on:click=move |_| on_antwort.run(Antwort::Auswahl(i))>
                            {text}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}
