//! Aufgabentyp „Zahl eingeben“.

use leptos::prelude::*;
use quiz_kern::frage::{Antwort, parse_zahl};

#[component]
pub fn ZahlAufgabe(einheit: Option<String>, on_antwort: Callback<Antwort>) -> impl IntoView {
    let text = RwSignal::new(String::new());
    // `None`, solange keine ganze Zahl dasteht. Dann bleibt „Prüfen“ grau.
    let wert = move || text.with(|t| parse_zahl(t));
    let absenden = move || {
        if let Some(zahl) = wert() {
            on_antwort.run(Antwort::Zahl(zahl));
        }
    };

    view! {
        <form on:submit=move |ev| {
            ev.prevent_default();
            absenden();
        }>
            <input
                class="zahl-eingabe"
                type="text"
                inputmode="numeric"
                autocomplete="off"
                placeholder="Zahl eingeben"
                prop:value=move || text.get()
                on:input=move |ev| text.set(event_target_value(&ev))
            />
            {move || {
                let unlesbar = text.with(|t| !t.trim().is_empty() && parse_zahl(t).is_none());
                unlesbar.then(|| view! { <p class="klein">"Bitte eine ganze Zahl eingeben, ohne Komma."</p> })
            }}
            {einheit.map(|einheit| view! { <p class="klein">{format!("Antwort in: {einheit}")}</p> })}
            <button class="haupt" type="submit" disabled=move || wert().is_none()>"Prüfen"</button>
        </form>
    }
}
