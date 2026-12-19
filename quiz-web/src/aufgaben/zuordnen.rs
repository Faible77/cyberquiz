//! Aufgabentyp „Zuordnen“: erst links antippen, dann rechts den Partner.
//! Bewusst ohne Ziehen (Drag & Drop), das ist auf dem Handy fummelig.

use leptos::prelude::*;
use quiz_kern::frage::Antwort;
use quiz_kern::mischen::mische;

use super::zufall;

#[component]
pub fn ZuordnenAufgabe(paare: Vec<(String, String)>, on_antwort: Callback<Antwort>) -> impl IntoView {
    let anzahl = paare.len();
    // Beide Seiten getrennt mischen, sonst stünden die Partner nebeneinander.
    let mut links: Vec<usize> = (0..anzahl).collect();
    mische(&mut links, zufall());
    let mut rechts: Vec<usize> = (0..anzahl).collect();
    mische(&mut rechts, zufall());

    // zuordnung[i] = Some(j): Links-Eintrag i (Originalindex) ist mit Rechts-Eintrag j verbunden.
    let zuordnung = RwSignal::new(vec![None::<usize>; anzahl]);
    let gewaehlt = RwSignal::new(None::<usize>);

    // Die Farbe eines Paars richtet sich nach der Zeile des linken Eintrags.
    let links_reihe = links.clone();
    let farbe_von = move |links_index: usize| {
        let zeile = links_reihe.iter().position(|&l| l == links_index).unwrap_or(0);
        format!(" paar-{zeile}")
    };

    let linke_spalte = links
        .iter()
        .map(|&i| {
            let text = paare[i].0.clone();
            let farbe_von = farbe_von.clone();
            let klasse = move || {
                let mut klasse = String::from("option");
                if gewaehlt.get() == Some(i) {
                    klasse.push_str(" gewaehlt");
                }
                if zuordnung.with(|z| z[i].is_some()) {
                    klasse.push_str(&farbe_von(i));
                }
                klasse
            };
            view! { <button class=klasse on:click=move |_| gewaehlt.set(Some(i))>{text}</button> }
        })
        .collect_view();

    let rechte_spalte = rechts
        .iter()
        .map(|&j| {
            let text = paare[j].1.clone();
            let farbe_von = farbe_von.clone();
            let klasse = move || {
                let mut klasse = String::from("option");
                if let Some(i) = zuordnung.with(|z| z.iter().position(|x| *x == Some(j))) {
                    klasse.push_str(&farbe_von(i));
                }
                klasse
            };
            let verbinden = move |_| {
                let Some(i) = gewaehlt.get_untracked() else { return };
                zuordnung.update(|z| {
                    // Ein rechter Eintrag gehört zu höchstens einem linken: alte Verbindung lösen.
                    for verbindung in z.iter_mut() {
                        if *verbindung == Some(j) {
                            *verbindung = None;
                        }
                    }
                    z[i] = Some(j);
                });
                gewaehlt.set(None);
            };
            view! { <button class=klasse on:click=verbinden>{text}</button> }
        })
        .collect_view();

    let alle_verbunden = move || zuordnung.with(|z| z.iter().all(Option::is_some));
    let pruefen = move |_| {
        let antwort = zuordnung.get_untracked().into_iter().map(|x| x.unwrap_or(usize::MAX)).collect();
        on_antwort.run(Antwort::Zuordnen(antwort));
    };

    view! {
        <p class="klein">"Tippe links einen Begriff an, dann rechts den passenden Partner."</p>
        <div class="zuordnen">
            <div class="spalte">{linke_spalte}</div>
            <div class="spalte">{rechte_spalte}</div>
        </div>
        <button class="haupt" disabled=move || !alle_verbunden() on:click=pruefen>"Prüfen"</button>
        <button
            class="link"
            on:click=move |_| {
                zuordnung.set(vec![None; anzahl]);
                gewaehlt.set(None);
            }
        >
            "Zurücksetzen"
        </button>
    }
}
