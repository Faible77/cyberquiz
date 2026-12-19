//! Ende einer Runde: wie viele richtig, was morgen wiederkommt.

use leptos::prelude::*;

use crate::app::Zustand;

#[component]
pub fn Zusammenfassung() -> impl IntoView {
    let z = expect_context::<Zustand>();
    let (richtig, gesamt, falsche) = z
        .runde
        .with_untracked(|runde| runde.as_ref().map(|laufend| laufend.runde.zusammenfassung()))
        .unwrap_or_default();
    let falsche_texte: Vec<String> = falsche.iter().filter_map(|id| z.frage(id)).map(|frage| frage.text).collect();

    view! {
        <h1>"Runde geschafft"</h1>
        <p class="ergebnis">{format!("{richtig} von {gesamt} richtig")}</p>
        {(!falsche_texte.is_empty())
            .then(|| {
                view! {
                    <h2>"Kommt morgen wieder"</h2>
                    <ul>{falsche_texte.into_iter().map(|text| view! { <li>{text}</li> }).collect_view()}</ul>
                }
            })}
        <button class="haupt" on:click=move |_| z.starte_runde()>"Noch eine Runde"</button>
        <nav class="unten">
            <button class="link" on:click=move |_| z.zur_uebersicht()>"Zur Übersicht"</button>
        </nav>
    }
}
