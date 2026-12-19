//! Lernstand exportieren (als Text kopieren) und importieren (Text einfügen).

use leptos::prelude::*;
use leptos::task::spawn_local;
use quiz_kern::lernstand::Lernstand;
use wasm_bindgen_futures::JsFuture;

use crate::app::Zustand;

#[component]
pub fn Sichern() -> impl IntoView {
    let z = expect_context::<Zustand>();
    let export = move || z.stand.with(Lernstand::zu_json);
    let eingabe = RwSignal::new(String::new());
    let meldung = RwSignal::new(None::<String>);
    let bestaetigen = RwSignal::new(false);

    let kopieren = move |_| {
        let text = export();
        // Die Zwischenablage antwortet „später“ (ein Promise). `spawn_local` wartet
        // im Hintergrund darauf, ohne die Oberfläche zu blockieren.
        spawn_local(async move {
            let Some(fenster) = web_sys::window() else { return };
            let ergebnis = JsFuture::from(fenster.navigator().clipboard().write_text(&text)).await;
            meldung.set(Some(match ergebnis {
                Ok(_) => "Kopiert. Füge den Text zum Beispiel in eine Notiz ein.".into(),
                Err(_) => "Kopieren ging nicht. Markiere den Text oben von Hand und kopiere ihn.".into(),
            }));
        });
    };

    let uebernehmen = move |_| {
        bestaetigen.set(false);
        match Lernstand::aus_json(eingabe.get_untracked().trim()) {
            Ok(neu) => {
                z.stand.set(neu);
                z.speichern();
                eingabe.set(String::new());
                meldung.set(Some("Lernstand übernommen.".into()));
            }
            Err(fehler) => {
                meldung.set(Some(format!("Nicht übernommen: {fehler} Dein bisheriger Stand ist unverändert.")));
            }
        }
    };

    view! {
        <h1>"Lernstand sichern"</h1>
        <p>"Dein Lernstand liegt nur in diesem Browser. Kopiere ihn ab und zu, dann kannst du ihn retten oder auf ein anderes Gerät mitnehmen."</p>

        <h2>"Sichern"</h2>
        <textarea class="json" readonly=true prop:value=export></textarea>
        <button class="haupt" on:click=kopieren>"Kopieren"</button>

        <h2>"Wiederherstellen"</h2>
        <textarea
            class="json"
            placeholder="Gesicherten Text hier einfügen"
            prop:value=move || eingabe.get()
            on:input=move |ev| eingabe.set(event_target_value(&ev))
        ></textarea>
        {move || {
            if bestaetigen.get() {
                view! {
                    <div class="bestaetigen">
                        <p>"Das ersetzt deinen aktuellen Lernstand. Fortfahren?"</p>
                        <button class="haupt" on:click=uebernehmen>"Ja, ersetzen"</button>
                        <button class="link" on:click=move |_| bestaetigen.set(false)>"Abbrechen"</button>
                    </div>
                }
                .into_any()
            } else {
                view! {
                    <button
                        class="zweit"
                        disabled=move || eingabe.with(|text| text.trim().is_empty())
                        on:click=move |_| bestaetigen.set(true)
                    >
                        "Übernehmen"
                    </button>
                }
                .into_any()
            }
        }}
        {move || meldung.get().map(|text| view! { <p class="meldung">{text}</p> })}
        <nav class="unten">
            <button class="link" on:click=move |_| z.zur_uebersicht()>"Zur Übersicht"</button>
        </nav>
    }
}
