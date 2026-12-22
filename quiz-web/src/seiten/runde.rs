//! Die Seite einer laufenden Runde: Frage zeigen, Antwort annehmen, Rückmeldung, weiter.

use leptos::prelude::*;
use quiz_kern::frage::{Antwort, Aufgabe, ist_richtig};
use quiz_kern::rechnen::konkretisiere;
use quiz_kern::runde::naechste_faelligkeit;

use crate::app::{Seite, Zustand};
use crate::aufgaben::auswahl::AuswahlAufgabe;
use crate::aufgaben::rueckmeldung::Rueckmeldung;
use crate::aufgaben::zahl::ZahlAufgabe;
use crate::aufgaben::zuordnen::ZuordnenAufgabe;
use crate::seiten::zusammenfassung::Zusammenfassung;
use crate::speicher::datum_text;

#[component]
fn FuerHeuteGeschafft() -> impl IntoView {
    let z = expect_context::<Zustand>();
    let naechste = z.fragen.with_value(|fragen| z.stand.with_untracked(|stand| naechste_faelligkeit(stand, fragen)));
    let text = match naechste {
        Some(tag) => format!("Die nächste Wiederholung ist {}.", datum_text(tag)),
        None => "Gerade gibt es nichts zu wiederholen.".into(),
    };
    view! {
        <h1>"Für heute geschafft"</h1>
        <p>{text}</p>
        <button class="haupt" on:click=move |_| z.zur_uebersicht()>"Zur Übersicht"</button>
    }
}

#[component]
pub fn RundeSeite() -> impl IntoView {
    let z = expect_context::<Zustand>();

    // Diese Funktion läuft neu, sobald sich `z.runde` oder `z.antwort` ändert.
    move || {
        let Some(laufend) = z.runde.get() else {
            return view! {
                <p>"Keine Runde aktiv."</p>
                <button class="haupt" on:click=move |_| z.starte_runde()>"Runde starten"</button>
            }
            .into_any();
        };
        let Some(posten) = laufend.runde.aktuell().cloned() else {
            // Leer von Anfang an → nichts zu tun. Sonst ist die Runde vorbei.
            return if laufend.runde.zusammenfassung().1 == 0 {
                view! { <FuerHeuteGeschafft/> }.into_any()
            } else {
                view! { <Zusammenfassung/> }.into_any()
            };
        };
        let Some(vorlage) = z.frage(&posten.frage_id) else {
            return view! { <p>"Frage nicht gefunden."</p> }.into_any();
        };
        // Rechenfragen bekommen hier ihre Zahlen. Alles Weitere nutzt diese Fassung.
        let frage = konkretisiere(&vorlage, posten.seed);

        let ist_wiederholung = posten.ist_wiederholung;
        let heute = laufend.heute;

        // Antwort annehmen: sofort in den Lernstand schreiben (außer bei Wiederholungen),
        // damit nichts verloren geht, falls die App danach geschlossen wird.
        let frage_fuer_pruefung = frage.clone();
        let on_antwort = Callback::new(move |antwort: Antwort| {
            if z.antwort.get_untracked().is_some() {
                return; // doppelt getippt
            }
            let richtig = ist_richtig(&frage_fuer_pruefung, &antwort);
            if !ist_wiederholung {
                z.stand.update(|stand| stand.eintragen(&frage_fuer_pruefung.id, richtig, heute));
                z.speichern();
            }
            z.antwort.set(Some((antwort, richtig)));
        });

        // Weiter: Runde einen Schritt voran, dabei die Wiederholung einplanen.
        let on_weiter = Callback::new(move |_: ()| {
            let Some((_, richtig)) = z.antwort.get_untracked() else { return };
            let mut fertig = false;
            z.runde.update(|runde| {
                if let Some(laufend) = runde.as_mut() {
                    laufend.runde.beantworte(richtig);
                    fertig = laufend.runde.aktuell().is_none();
                }
            });
            z.antwort.set(None);
            if fertig {
                z.seite.set(Seite::Zusammenfassung);
            }
        });

        let inhalt = match z.antwort.get() {
            Some((antwort, richtig)) => view! {
                <Rueckmeldung frage=frage.clone() antwort richtig ist_wiederholung on_weiter/>
            }
            .into_any(),
            None => match frage.aufgabe.clone() {
                Aufgabe::Auswahl { optionen, .. } => view! { <AuswahlAufgabe optionen on_antwort/> }.into_any(),
                Aufgabe::Zuordnen { paare } => view! { <ZuordnenAufgabe paare on_antwort/> }.into_any(),
                Aufgabe::Zahl { einheit, .. } => view! { <ZahlAufgabe einheit on_antwort/> }.into_any(),
                // Nach `konkretisiere` kommt das nicht mehr vor, der match muss trotzdem vollständig sein.
                Aufgabe::Rechnen { .. } => view! { <p>"Diese Frage konnte nicht erzeugt werden."</p> }.into_any(),
            },
        };

        view! {
            <div class="kopfzeile">
                <span>{format!("{} · {}", frage.thema.titel(), frage.grad.titel())}</span>
                {ist_wiederholung.then(|| view! { <span class="schild">"Wiederholung"</span> })}
            </div>
            <p class="fragetext">{frage.text.clone()}</p>
            {inhalt}
            <nav class="unten">
                <button class="link" on:click=move |_| z.zur_uebersicht()>"Runde beenden"</button>
            </nav>
        }
        .into_any()
    }
}
