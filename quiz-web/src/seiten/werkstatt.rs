//! Die Werkstatt: interaktive Darstellungen zum Ausprobieren, ohne Bewertung.

use leptos::prelude::*;

use crate::app::{Seite, Zustand};
use crate::demos::bit_schalter::BitSchalter;
use crate::demos::passwort_rechner::PasswortRechner;

/// (id, Titel, ein Satz Beschreibung). Die ids müssen zu `BEKANNTE_DEMOS` im Kern passen.
const DEMOS: [(&str, &str, &str); 2] = [
    ("bit-schalter", "Bit-Schalter", "Acht Schalter umlegen und sehen, welche Zahl und welches Zeichen daraus wird."),
    ("passwort-rechner", "Passwort-Rechner", "Länge und Zeichenvorrat ändern und sehen, wie lange Raten dauert."),
];

#[component]
pub fn Werkstatt(demo: Option<String>) -> impl IntoView {
    let z = expect_context::<Zustand>();
    // Kommt man aus einer laufenden Runde? Dann führt „Zurück“ wieder dorthin.
    let aus_runde = z.runde.with_untracked(|runde| runde.as_ref().is_some_and(|l| l.runde.aktuell().is_some()));

    let inhalt = match demo.as_deref() {
        Some("bit-schalter") => view! { <BitSchalter/> }.into_any(),
        Some("passwort-rechner") => view! { <PasswortRechner/> }.into_any(),
        _ => view! {
            <h1>"Werkstatt"</h1>
            <p class="unterzeile">"Hier kannst du ausprobieren, ohne dass etwas bewertet wird."</p>
            <ul class="demo-liste">
                {DEMOS
                    .iter()
                    .map(|(id, titel, beschreibung)| {
                        view! {
                            <li>
                                <button on:click=move |_| z.seite.set(Seite::Werkstatt(Some(id.to_string())))>
                                    <strong>{*titel}</strong>
                                    <span class="klein">{*beschreibung}</span>
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        }
        .into_any(),
    };
    let ist_liste = demo.is_none();

    view! {
        {inhalt}
        <nav class="unten">
            {if aus_runde {
                view! { <button class="link" on:click=move |_| z.seite.set(Seite::Runde)>"Zurück zur Frage"</button> }
                    .into_any()
            } else if ist_liste {
                view! { <button class="link" on:click=move |_| z.zur_uebersicht()>"Zur Übersicht"</button> }.into_any()
            } else {
                view! {
                    <button class="link" on:click=move |_| z.seite.set(Seite::Werkstatt(None))>"Zur Werkstatt"</button>
                }
                .into_any()
            }}
        </nav>
    }
}
