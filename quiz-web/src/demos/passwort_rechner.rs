//! Passwort-Rechner: Wie lange dauert es, alle Möglichkeiten durchzuprobieren?

use leptos::prelude::*;
use quiz_kern::passwort::{RATEN, ZEICHENVORRAT, dauer_sekunden, kombinationen, lesbare_dauer, mit_tausenderpunkten};

/// Große Zahlen als „6,1 · 10^15“, kleine mit Tausenderpunkten.
fn als_text(zahl: f64) -> String {
    if zahl < 1e6 {
        return mit_tausenderpunkten(zahl.round() as u64);
    }
    let exponent = zahl.log10().floor();
    let mantisse = zahl / 10f64.powf(exponent);
    format!("{} · 10^{}", format!("{mantisse:.1}").replace('.', ","), exponent as i32)
}

#[component]
pub fn PasswortRechner() -> impl IntoView {
    let laenge = RwSignal::new(8u32);
    let vorrat_index = RwSignal::new(ZEICHENVORRAT.len() - 1);
    let moeglichkeiten = move || kombinationen(laenge.get(), ZEICHENVORRAT[vorrat_index.get()].1);

    view! {
        <h1>"Passwort-Rechner"</h1>
        <p>"Wie lange braucht ein Angreifer, um durch Ausprobieren jedes mögliche Passwort zu testen?"</p>

        <h2>{move || format!("Länge: {} Zeichen", laenge.get())}</h2>
        <input
            type="range"
            min="4"
            max="20"
            prop:value=move || laenge.get().to_string()
            on:input=move |ev| {
                if let Ok(wert) = event_target_value(&ev).parse() {
                    laenge.set(wert);
                }
            }
        />

        <h2>"Zeichenvorrat"</h2>
        <select on:change=move |ev| {
            if let Ok(index) = event_target_value(&ev).parse::<usize>() {
                vorrat_index.set(index.min(ZEICHENVORRAT.len() - 1));
            }
        }>
            {ZEICHENVORRAT
                .iter()
                .enumerate()
                .map(|(i, (name, anzahl))| {
                    view! {
                        <option value=i.to_string() selected=move || vorrat_index.get() == i>
                            {format!("{name} ({anzahl} Zeichen)")}
                        </option>
                    }
                })
                .collect_view()}
        </select>

        <p class="ergebnis">{move || format!("{} Möglichkeiten", als_text(moeglichkeiten()))}</p>
        {RATEN
            .iter()
            .map(|(name, pro_sekunde)| {
                view! {
                    <div class="dauer">
                        <span>{*name}</span>
                        <strong>{move || lesbare_dauer(dauer_sekunden(moeglichkeiten(), *pro_sekunde))}</strong>
                    </div>
                }
            })
            .collect_view()}

        <p class="klein">
            "Rechenbeispiel: Die Raten sind Annahmen zur Größenordnung. Angegeben ist die Zeit für "
            "alle Möglichkeiten. Langsame Passwort-Hashes wie bcrypt bremsen Angreifer um viele Zehnerpotenzen."
        </p>
        <div class="karte">
            <strong>"Probier mal:"</strong>
            <ul>
                <li>"8 Zeichen mit Sonderzeichen, dann 12 Zeichen nur Kleinbuchstaben. Was hält länger?"</li>
                <li>"Ein Zeichen mehr gegen eine größere Zeichenauswahl."</li>
            </ul>
            <p class="klein">"Das gilt nur für zufällige Zeichen. Wörter und Muster rät ein Angreifer viel schneller."</p>
        </div>
    }
}
