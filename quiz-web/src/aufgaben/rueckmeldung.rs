//! Rückmeldung nach einer Antwort: richtig oder falsch, Lösung, Erklärung.

use leptos::prelude::*;
use quiz_kern::frage::{Antwort, Aufgabe, Frage};
use quiz_kern::passwort::mit_tausenderpunkten;

use crate::app::{Seite, Zustand};

fn zahl_text(zahl: i64) -> String {
    if zahl >= 0 { mit_tausenderpunkten(zahl as u64) } else { zahl.to_string() }
}

/// Die Zeilen der Lösung, je nach Aufgabentyp. Falsche Teile bekommen die Klasse "falsch".
fn loesung(frage: &Frage, antwort: &Antwort) -> Vec<AnyView> {
    match (&frage.aufgabe, antwort) {
        (Aufgabe::Auswahl { optionen, richtig }, Antwort::Auswahl(gewaehlt)) => {
            let mut zeilen =
                vec![view! { <li>"Richtig ist: " <strong>{optionen[*richtig].clone()}</strong></li> }.into_any()];
            if gewaehlt != richtig {
                let deine = optionen.get(*gewaehlt).cloned().unwrap_or_default();
                zeilen.push(view! { <li class="falsch">"Deine Antwort: " {deine}</li> }.into_any());
            }
            zeilen
        }
        (Aufgabe::Zuordnen { paare }, Antwort::Zuordnen(zuordnung)) => paare
            .iter()
            .enumerate()
            .map(|(i, (links, rechts))| {
                // Wurde links i etwas anderes zugeordnet? Dann daneben zeigen, was.
                let falsch = zuordnung
                    .get(i)
                    .filter(|&&j| j != i)
                    .and_then(|&j| paare.get(j))
                    .map(|(_, gewaehlt)| format!(" (du: {gewaehlt})"));
                view! {
                    <li>
                        {format!("{links} ↔ {rechts}")}
                        {falsch.map(|text| view! { <span class="falsch">{text}</span> })}
                    </li>
                }
                .into_any()
            })
            .collect(),
        (Aufgabe::Zahl { loesung, einheit }, Antwort::Zahl(eingabe)) => {
            let einheit = einheit.clone().unwrap_or_default();
            let mut zeilen = vec![
                view! { <li>"Lösung: " <strong>{format!("{} {einheit}", zahl_text(*loesung))}</strong></li> }
                    .into_any(),
            ];
            if eingabe != loesung {
                zeilen.push(view! { <li class="falsch">{format!("Deine Eingabe: {}", zahl_text(*eingabe))}</li> }.into_any());
            }
            zeilen
        }
        _ => Vec::new(),
    }
}

#[component]
pub fn Rueckmeldung(
    frage: Frage,
    antwort: Antwort,
    richtig: bool,
    ist_wiederholung: bool,
    on_weiter: Callback<()>,
) -> impl IntoView {
    let z = expect_context::<Zustand>();
    let wie_weiter = match (richtig, ist_wiederholung) {
        (true, _) => None,
        (false, false) => Some("Die Frage kommt in dieser Runde gleich noch einmal und morgen wieder."),
        (false, true) => Some("Morgen kommt sie wieder."),
    };
    let zeilen = loesung(&frage, &antwort);

    view! {
        <p class=if richtig { "ergebnis gut" } else { "ergebnis schlecht" }>
            {if richtig { "Richtig ✓" } else { "Leider falsch" }}
        </p>
        {wie_weiter.map(|text| view! { <p class="klein">{text}</p> })}
        <ul class="loesung">{zeilen}</ul>
        <div class="karte erklaerung">
            <p>{frage.erklaerung.clone()}</p>
        </div>
        {frage
            .demo
            .clone()
            .map(|demo| {
                view! {
                    <button class="zweit" on:click=move |_| z.seite.set(Seite::Werkstatt(Some(demo.clone())))>
                        "Ausprobieren"
                    </button>
                }
            })}
        <button class="haupt" on:click=move |_| on_weiter.run(())>"Weiter"</button>
    }
}
