"""Erzeugt die App-Icons (Schild auf dunklem Grund) nur mit der Python-Standardbibliothek.

Aufruf aus dem Projektordner:  python werkzeuge/icon.py
"""

import struct
import zlib
from pathlib import Path

GRUND = (0x0F, 0x1B, 0x2D)
SCHILD = (0x4C, 0x8D, 0xFF)
KANTE = (0xE6, 0xED, 0xF6)


def im_schild(x: float, y: float, rand: float = 0.0) -> bool:
    """Liegt der Punkt (0..1, 0..1) im Schild? `rand` verkleinert das Schild nach innen."""
    links, rechts, oben, mitte, spitze = 0.25 + rand, 0.75 - rand, 0.22 + rand, 0.52, 0.82 - rand * 1.6
    if y < oben or y > spitze:
        return False
    if y <= mitte:
        return links <= x <= rechts
    # unterer Teil: läuft zur Spitze hin zusammen
    anteil = (y - mitte) / (spitze - mitte)
    halbe_breite = (rechts - links) / 2 * (1 - anteil)
    return abs(x - 0.5) <= halbe_breite


def farbe(x: float, y: float) -> tuple:
    if im_schild(x, y, 0.035):
        return SCHILD
    if im_schild(x, y):
        return KANTE
    return GRUND


def png(groesse: int) -> bytes:
    unter = 4  # Kantenglättung: 4×4 Unterpunkte pro Pixel
    zeilen = bytearray()
    for py in range(groesse):
        zeilen.append(0)  # Filtertyp „keiner“
        for px in range(groesse):
            summe = [0, 0, 0]
            for uy in range(unter):
                for ux in range(unter):
                    f = farbe((px + (ux + 0.5) / unter) / groesse, (py + (uy + 0.5) / unter) / groesse)
                    for k in range(3):
                        summe[k] += f[k]
            zeilen.extend(round(s / unter**2) for s in summe)

    def block(art: bytes, daten: bytes) -> bytes:
        return struct.pack(">I", len(daten)) + art + daten + struct.pack(">I", zlib.crc32(art + daten))

    kopf = struct.pack(">IIBBBBB", groesse, groesse, 8, 2, 0, 0, 0)  # 8 Bit, RGB
    return b"\x89PNG\r\n\x1a\n" + block(b"IHDR", kopf) + block(b"IDAT", zlib.compress(bytes(zeilen), 9)) + block(b"IEND", b"")


if __name__ == "__main__":
    ziel = Path(__file__).resolve().parent.parent / "quiz-web" / "public"
    for groesse in (192, 512):
        (ziel / f"icon-{groesse}.png").write_bytes(png(groesse))
        print(f"icon-{groesse}.png geschrieben")
