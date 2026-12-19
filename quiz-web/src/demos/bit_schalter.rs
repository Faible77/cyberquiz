//! Bit-Schalter: 8 Schalter → Dezimalzahl, Hex, Zeichen.

use leptos::prelude::*;
use quiz_kern::umrechnung::{als_hex, als_zeichen, bits_zu_zahl};

const STELLENWERTE: [u8; 8] = [128, 64, 32, 16, 8, 4, 2, 1];

#[component]
pub fn BitSchalter() -> impl IntoView {
    let bits = RwSignal::new([false; 8]);
    let zahl = move || bits.with(|b| bits_zu_zahl(*b));

    view! {
        <h1>"Bit-Schalter"</h1>
        <p>"Ein Byte sind 8 Bit. Jedes Bit ist ein Schalter: 0 oder 1. Tippe die Schalter an."</p>
        <div class="bits">
            {(0..8)
                .map(|i| {
                    let an = move || bits.with(|b| b[i]);
                    view! {
                        <button
                            class=move || if an() { "bit an" } else { "bit" }
                            on:click=move |_| bits.update(|b| b[i] = !b[i])
                        >
                            {move || if an() { "1" } else { "0" }}
                        </button>
                    }
                })
                .collect_view()}
            {STELLENWERTE.iter().map(|wert| view! { <span class="stellenwert">{*wert}</span> }).collect_view()}
        </div>
        <div class="anzeige">
            <div>"Dezimal" <strong>{move || zahl().to_string()}</strong></div>
            <div>"Hex" <strong>{move || als_hex(zahl())}</strong></div>
            <div>
                "Zeichen"
                <strong>
                    {move || match als_zeichen(zahl()) {
                        Some(' ') => "␣".to_string(),
                        Some(zeichen) => zeichen.to_string(),
                        None => "–".to_string(),
                    }}
                </strong>
            </div>
        </div>
        <p class="klein">
            "Die Zahl ist die Summe der Stellenwerte unter den Einsen. Als Zeichen gilt die ASCII-Tabelle: "
            "65 ist „A“, 97 ist „a“. Unter 32 und ab 127 gibt es kein druckbares Zeichen (–)."
        </p>
        <div class="karte">
            <strong>"Probier mal:"</strong>
            <ul>
                <li>"Nur den rechten Schalter an: 1. Dann einen weiter links: Der Wert verdoppelt sich."</li>
                <li>"Alle an: 255, die größte Zahl in einem Byte."</li>
                <li>"0100 0001 ergibt 65, also „A“."</li>
            </ul>
        </div>
        <button class="zweit" on:click=move |_| bits.set([false; 8])>"Alle aus"</button>
    }
}
