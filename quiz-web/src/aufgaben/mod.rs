//! Die Aufgabentypen und die Rückmeldung nach einer Antwort.

pub mod auswahl;
pub mod rueckmeldung;
pub mod zahl;
pub mod zuordnen;

/// Ein Zufallswert als Startwert für `mische`. Kommt vom Browser.
/// Eine Kommazahl liefert nur 53 zufällige Bits, deshalb zwei Hälften zu je 32 Bit.
pub fn zufall() -> u64 {
    let haelfte = || (js_sys::Math::random() * 4_294_967_296.0) as u64;
    (haelfte() << 32) | haelfte()
}
