//! Einstieg der Web-App. Die eigentliche Logik steckt in `quiz-kern`,
//! hier geht es nur um die Darstellung im Browser.

mod app;
mod aufgaben;
mod demos;
mod seiten;
mod speicher;

fn main() {
    // Bei einem Absturz (panic) landet die Meldung lesbar in der Browser-Konsole
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
