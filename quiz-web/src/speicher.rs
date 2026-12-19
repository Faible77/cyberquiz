//! Lernstand im Browser speichern (`localStorage`) und das heutige Datum als Tagesnummer.

use quiz_kern::lernstand::Lernstand;

pub const SPEICHER_SCHLUESSEL: &str = "cyberquiz-lernstand";
pub const DEFEKT_SCHLUESSEL: &str = "cyberquiz-lernstand-defekt";

const OHNE_SPEICHER: &str = "Speichern ist in diesem Browser nicht möglich, zum Beispiel im privaten Modus. \
Du kannst üben, aber dein Lernstand geht beim Schließen verloren.";

const MS_PRO_TAG: f64 = 86_400_000.0;

/// Der Speicher des Browsers, falls verfügbar. Jeder Schritt kann scheitern,
/// deshalb die Kette aus `?` (bei `None` sofort `None` zurückgeben).
fn speicher() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

/// Heute als Tagesnummer (Tage seit 1.1.1970) in *Ortszeit*.
/// So wechselt der Tag um Mitternacht der eingestellten Zeitzone, nicht um Mitternacht UTC.
pub fn heute() -> u32 {
    let jetzt = js_sys::Date::new_0();
    // getTimezoneOffset: Minuten, die UTC *vor* der Ortszeit liegt (östlich von UTC negativ)
    let lokal_ms = jetzt.get_time() - jetzt.get_timezone_offset() * 60_000.0;
    (lokal_ms / MS_PRO_TAG).floor() as u32
}

/// Eine Tagesnummer als Text: "heute", "morgen" oder "am 24.12.2026".
pub fn datum_text(tag: u32) -> String {
    let heute = heute();
    if tag <= heute {
        return "heute".into();
    }
    if tag == heute + 1 {
        return "morgen".into();
    }
    // Die Tagesnummer ist schon in Ortszeit, deshalb hier die UTC-Werte lesen.
    let datum = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(f64::from(tag) * MS_PRO_TAG));
    format!("am {:02}.{:02}.{}", datum.get_utc_date(), datum.get_utc_month() + 1, datum.get_utc_full_year())
}

/// Lädt den Lernstand. Der zweite Wert ist ein Hinweis für die Oberfläche, falls etwas nicht stimmt.
pub fn lade_lernstand() -> (Lernstand, Option<String>) {
    let Some(speicher) = speicher() else {
        return (Lernstand::leer(), Some(OHNE_SPEICHER.into()));
    };
    match speicher.get_item(SPEICHER_SCHLUESSEL) {
        Ok(Some(text)) => match Lernstand::aus_json(&text) {
            Ok(stand) => (stand, None),
            Err(fehler) => {
                // Nicht wegwerfen: Der kaputte Text wird beiseitegelegt, bevor neu begonnen wird.
                let _ = speicher.set_item(DEFEKT_SCHLUESSEL, &text);
                let hinweis = format!(
                    "Der gespeicherte Lernstand war nicht lesbar und wurde beiseitegelegt. \
                     Es geht mit einem leeren Stand weiter. ({fehler})"
                );
                (Lernstand::leer(), Some(hinweis))
            }
        },
        Ok(None) => (Lernstand::leer(), None),
        Err(_) => (Lernstand::leer(), Some(OHNE_SPEICHER.into())),
    }
}

/// Speichert den Lernstand. `false`, wenn der Browser es nicht zulässt.
pub fn speichere_lernstand(stand: &Lernstand) -> bool {
    speicher().is_some_and(|speicher| speicher.set_item(SPEICHER_SCHLUESSEL, &stand.zu_json()).is_ok())
}

const FARBE_SCHLUESSEL: &str = "cyberquiz-farbe";

/// Ist gerade die helle Darstellung eingestellt? Standard ist dunkel.
pub fn ist_hell() -> bool {
    speicher()
        .and_then(|s| s.get_item(FARBE_SCHLUESSEL).ok().flatten())
        .is_some_and(|wert| wert == "hell")
}

/// Schaltet zwischen hell und dunkel um und merkt sich die Wahl.
/// Die Farben selbst stehen im CSS von index.html; hier wird nur das
/// Merkmal `data-farbe="hell"` am <html> gesetzt oder entfernt.
pub fn setze_hell(hell: bool) {
    if let Some(wurzel) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.document_element()) {
        let _ = if hell { wurzel.set_attribute("data-farbe", "hell") } else { wurzel.remove_attribute("data-farbe") };
    }
    if let Some(s) = speicher() {
        let _ = if hell { s.set_item(FARBE_SCHLUESSEL, "hell") } else { s.remove_item(FARBE_SCHLUESSEL) };
    }
}
