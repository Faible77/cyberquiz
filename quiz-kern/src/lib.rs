//! Die Logik des Quiz, ganz ohne Browser.
//!
//! Alles hier lässt sich mit `cargo test -p quiz-kern` lokal prüfen.
//! Die Oberfläche (`quiz-web`) ruft nur diese Funktionen auf.

pub mod demos;
pub mod frage;
pub mod fragen;
pub mod kasten;
pub mod freischaltung;
pub mod lernstand;
pub mod mischen;
pub mod passwort;
pub mod raster;
pub mod rechnen;
pub mod runde;
pub mod umrechnung;
pub mod zufall;

#[cfg(test)]
mod testhilfe;
