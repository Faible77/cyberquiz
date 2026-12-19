
## Stufe 1

### Was ist ein Bit? (s1-bit)

- **✓** Die kleinste Informationseinheit: 0 oder 1
- – Ein Buchstabe im Speicher
- – Eine Gruppe aus acht Nullen und Einsen
- – Ein Bauteil im Prozessor

*Thema:* Computer · *Erklärung:* Ein Bit kennt genau zwei Zustände, 0 oder 1, zum Beispiel Strom aus oder an. Alles im Computer, auch Text, Bilder und Programme, besteht aus vielen solchen Bits. Acht Bits zusammen heißen ein Byte.
 · *Ausprobieren:* bit-schalter

### Wie viele Bit hat ein Byte? (s1-byte-bits)

- Lösung: **8** Bit

*Thema:* Computer · *Erklärung:* Ein Byte besteht aus 8 Bit. Das Byte ist die Grundeinheit, in der Speicher gezählt wird: Kilobyte, Megabyte, Gigabyte.

### Wie viele verschiedene Werte kann ein Byte darstellen? (s1-byte-werte)

- Lösung: **256** Werte

*Thema:* Computer · *Erklärung:* Jedes der 8 Bits hat 2 Zustände. Das ergibt 2 · 2 · 2 · 2 · 2 · 2 · 2 · 2 = 2⁸ = 256 Möglichkeiten, also die Zahlen 0 bis 255.
 · *Ausprobieren:* bit-schalter

### Welche Dezimalzahl ergibt die Binärzahl 1010? (s1-binaer-1010)

- Lösung: **10** 

*Thema:* Computer · *Erklärung:* Von rechts haben die Stellen die Werte 1, 2, 4, 8. Bei 1010 sind die Stellen 8 und 2 gesetzt: 8 + 2 = 10.
 · *Ausprobieren:* bit-schalter

### Ein Byte hat den Wert 0000 0011 (also 3). Was passiert, wenn man alle Bits um eine Stelle nach links schiebt? (s1-links-schieben)

- **✓** Der Wert verdoppelt sich auf 6
- – Der Wert halbiert sich
- – Der Wert wird um 1 größer
- – Der Wert bleibt gleich, nur die Darstellung ändert sich

*Thema:* Computer · *Erklärung:* Jede Stelle ist doppelt so viel wert wie die rechts daneben. Rückt jedes Bit eine Stelle nach links, verdoppelt sich sein Wert: Aus 0000 0011 (2 + 1 = 3) wird 0000 0110 (4 + 2 = 6). Genauso verzehnfacht sich im Dezimalsystem eine Zahl, wenn man eine Null anhängt.
 · *Ausprobieren:* bit-schalter

### Welche Aufgabe hat der Prozessor (CPU)? (s1-cpu)

- **✓** Er führt die Befehle von Programmen aus und rechnet
- – Er speichert Dateien dauerhaft
- – Er stellt die Internetverbindung her
- – Er versorgt den Computer mit Strom

*Thema:* Computer · *Erklärung:* Die CPU (Central Processing Unit) arbeitet die Befehle der Programme ab: rechnen, vergleichen, Daten verschieben. Dauerhaft gespeichert wird auf SSD oder Festplatte, die Netzverbindung macht ein Netzwerkchip.

### Was passiert mit dem Inhalt des Arbeitsspeichers (RAM), wenn das Gerät plötzlich ohne Strom ist (Stecker gezogen, kein Akku)? (s1-ram)

- **✓** Er geht verloren
- – Er wird im letzten Moment auf die SSD gerettet
- – Er bleibt erhalten, bis man ihn löscht
- – Er wird in die Cloud hochgeladen

*Thema:* Computer · *Erklärung:* RAM ist flüchtig: Er hält seine Daten nur, solange Strom fließt. Deshalb sind Änderungen weg, die noch nicht gespeichert waren. Dauerhaft bleibt nur, was auf SSD, Festplatte oder einem anderen Speicher liegt.

### Ordne die Speicherarten ihren Eigenschaften zu. (s1-speicherarten)

- RAM ↔ schnell und flüchtig, für laufende Programme
- SSD ↔ dauerhaft, ohne bewegliche Teile
- Festplatte (HDD) ↔ dauerhaft, mit drehenden Scheiben
- CPU-Cache ↔ winzig und am schnellsten, direkt im Prozessor

*Thema:* Computer · *Erklärung:* Je näher am Prozessor, desto schneller und kleiner: Cache, dann RAM, dann SSD, dann Festplatte. RAM und Cache verlieren ihren Inhalt ohne Strom, SSD und Festplatte nicht.

### Was ist die Hauptaufgabe eines Betriebssystems wie Windows, Android oder Linux? (s1-betriebssystem)

- **✓** Es verwaltet die Hardware und teilt sie den Programmen zu
- – Es schützt den Computer zuverlässig vor allen Viren
- – Es ist das Programm, mit dem man im Internet surft
- – Es hält die Uhrzeit, während der Computer ausgeschaltet ist

*Thema:* Computer · *Erklärung:* Das Betriebssystem sitzt zwischen Hardware und Programmen. Es verteilt Prozessorzeit und Speicher, regelt Zugriffe auf Dateien und Geräte und trennt Programme voneinander. Schutz vor allen Viren kann es nicht garantieren, und die Uhr läuft beim ausgeschalteten PC über eine kleine Batterie auf der Hauptplatine.

### Ordne die Dateiendungen zu. (s1-dateiendungen)

- .txt ↔ reiner Text
- .jpg ↔ Foto
- .exe ↔ ausführbares Programm unter Windows
- .zip ↔ gepacktes Archiv

*Thema:* Computer · *Erklärung:* Unter Windows sagt die Endung, womit eine Datei geöffnet wird. Besonders wichtig ist .exe: Eine solche Datei wird beim Doppelklick als Programm ausgeführt.

### Eine E-Mail hat den Anhang „Rechnung.pdf.exe“. Was ist das? (s1-doppelte-endung)

- **✓** Ein Programm, das beim Öffnen ausgeführt wird
- – Ein PDF-Dokument
- – Ein PDF, das nur unter Windows geöffnet werden kann
- – Eine beschädigte Datei

*Thema:* Sicherheit · *Erklärung:* Es zählt nur die letzte Endung, hier .exe. Windows blendet bekannte Endungen standardmäßig aus. Dann sieht die Datei aus wie „Rechnung.pdf“, ist aber ein Programm. Ein alter, aber immer noch verbreiteter Trick, um Schadsoftware unterzuschieben.

### Ordne die Größeneinheiten zu. (s1-einheiten)

- Kilobyte (kB) ↔ etwa tausend Byte
- Megabyte (MB) ↔ etwa eine Million Byte
- Gigabyte (GB) ↔ etwa eine Milliarde Byte
- Terabyte (TB) ↔ etwa eine Billion Byte

*Thema:* Computer · *Erklärung:* Jede Stufe ist rund tausendmal größer als die vorige. „Etwa“, weil oft mit 1024 statt 1000 gerechnet wird. Deshalb zeigt eine 1-TB-Festplatte im Computer manchmal nur rund 931 „GB“ an.

### Was macht ein Passwort am wirksamsten schwerer zu erraten? (s1-passwort-laenge)

- **✓** Mehr Länge
- – Ein Ausrufezeichen am Ende
- – Den ersten Buchstaben großschreiben
- – Ein Wort aus dem Wörterbuch rückwärts schreiben

*Thema:* Sicherheit · *Erklärung:* Jedes zusätzliche zufällige Zeichen vervielfacht die Zahl der Möglichkeiten. Großbuchstabe vorn, Ausrufezeichen hinten oder rückwärts geschriebene Wörter sind so verbreitete Muster, dass Angreifer sie zuerst ausprobieren.
 · *Ausprobieren:* passwort-rechner

### Wie viele verschiedene vierstellige PINs gibt es mit den Ziffern 0 bis 9? (s1-pin-moeglichkeiten)

- Lösung: **10000** PINs

*Thema:* Sicherheit · *Erklärung:* Jede Stelle hat 10 Möglichkeiten: 10 · 10 · 10 · 10 = 10 000, von 0000 bis 9999. Das ist wenig. Eine PIN schützt nur, weil Karte oder Handy nach wenigen Fehlversuchen sperren oder immer länger warten lassen.
 · *Ausprobieren:* passwort-rechner

### Warum sollte man dasselbe Passwort nicht für mehrere Dienste verwenden? (s1-passwort-wiederverwenden)

- **✓** Wird ein Dienst gehackt, probieren Angreifer das Passwort automatisch bei anderen Diensten aus
- – Weil Passwörter sonst schneller ablaufen
- – Weil die Dienste Passwörter untereinander austauschen
- – Weil die Anmeldung sonst langsamer wird

*Thema:* Sicherheit · *Erklärung:* Gestohlene Zugangsdaten werden in großen Listen gehandelt und automatisch bei vielen anderen Diensten durchprobiert. Das heißt „Credential Stuffing“. Mit einem eigenen Passwort pro Dienst, am einfachsten aus einem Passwortmanager, bleibt ein Leck auf einen Dienst begrenzt.


## Stufe 2

### Wozu dient eine IP-Adresse? (s2-ip-adresse)

- **✓** Sie bezeichnet ein Gerät im Netz, damit Daten dort ankommen
- – Sie ist das Passwort für das WLAN
- – Sie ist der Name einer Webseite
- – Sie zeigt an, welcher Browser benutzt wird

*Thema:* Netzwerk · *Erklärung:* Wie eine Postanschrift: Jedes Datenpaket trägt die IP-Adresse von Absender und Empfänger, damit es unterwegs richtig weitergeleitet wird. Namen wie beispiel-shop.de werden erst in IP-Adressen übersetzt.

### Welche dieser Angaben ist eine gültige IPv4-Adresse? (s2-ipv4-format)

- **✓** 192.168.1.20
- – 192.168.1.300
- – 192.168.1
- – 192,168,1,20

*Thema:* Netzwerk · *Erklärung:* Eine IPv4-Adresse besteht aus vier Zahlen, getrennt durch Punkte. Jede Zahl ist ein Byte, also 0 bis 255. 300 ist zu groß, drei Zahlen sind zu wenig, und Kommas sind kein gültiges Trennzeichen.
 · *Ausprobieren:* bit-schalter

### Wie viele Bit lang ist eine IPv4-Adresse? (s2-ipv4-bits)

- Lösung: **32** Bit

*Thema:* Netzwerk · *Erklärung:* Vier Zahlen zu je einem Byte: 4 · 8 = 32 Bit. Damit gibt es nur gut 4 Milliarden IPv4-Adressen, zu wenig für alle Geräte der Welt. Deshalb gibt es IPv6 mit 128 Bit.
 · *Ausprobieren:* bit-schalter

### Was macht der Router zu Hause? (s2-router)

- **✓** Er verbindet das Heimnetz mit dem Internet und leitet die Daten weiter
- – Er speichert alle besuchten Webseiten
- – Er macht das Internet schneller, als der Vertrag erlaubt
- – Er ist ein Virenscanner für alle Geräte

*Thema:* Netzwerk · *Erklärung:* Der Router ist die Grenzstelle zwischen deinem Heimnetz und dem Internet. Er schickt Pakete hinaus und verteilt die Antworten an das richtige Gerät zu Hause. Meist stellt er auch das WLAN bereit.

### Dein Handy hat im WLAN die Adresse 192.168.178.23. Was bedeutet das? (s2-private-ip)

- **✓** Es ist eine private Adresse, die nur im Heimnetz gilt
- – Jeder im Internet kann das Handy unter dieser Adresse erreichen
- – Das Handy ist gerade mit einem Server in Deutschland verbunden
- – Das Handy hat keine Internetverbindung

*Thema:* Netzwerk · *Erklärung:* Adressen, die mit 192.168. beginnen, sind für private Netze reserviert. Millionen Heimnetze benutzen dieselben Adressen. Nach außen tritt das Heimnetz bei IPv4 meist mit einer gemeinsamen öffentlichen Adresse auf. Wie das funktioniert (NAT), kommt in Stufe 4.

### Welche WLAN-Verschlüsselung sollte man verwenden? (s2-wlan-verschluesselung)

- **✓** WPA3, oder WPA2, wenn ein Gerät WPA3 nicht kann
- – WEP
- – Gar keine, wenn der WLAN-Name versteckt ist
- – WPS

*Thema:* Sicherheit · *Erklärung:* WEP ist seit vielen Jahren in Minuten zu knacken. Ein versteckter Name schützt nicht: Geräte verraten ihn beim Verbinden. WPS ist kein Verschlüsselungsverfahren, sondern eine Einrichtungshilfe per Knopf oder PIN, die selbst Schwachstellen hat und besser abgeschaltet bleibt.

### Ordne die Teile der Adresse https://www.beispiel-shop.de/warenkorb?id=7 zu. (s2-url-teile)

- https ↔ Protokoll
- www.beispiel-shop.de ↔ Rechnername (Domain)
- /warenkorb ↔ Pfad auf dem Server
- ?id=7 ↔ Parameter

*Thema:* Netzwerk · *Erklärung:* Das Protokoll sagt, wie gesprochen wird. Die Domain sagt, mit welchem Server. Der Pfad sagt, welche Seite gemeint ist. Parameter geben Zusatzangaben mit. Wer eine Adresse prüfen will, schaut vor allem auf die Domain.

### Die (erfundene) Musterbank hat die Domain musterbank.de. Welche Adresse gehört wirklich zu ihr? (s2-domain-echt)

- **✓** https://login.musterbank.de/konto
- – https://musterbank.de.konto-check.xyz/login
- – https://musterbank-login.de/konto
- – https://www.musterbank.de-sicherheit.com

*Thema:* Sicherheit · *Erklärung:* Entscheidend ist der Rechnername zwischen „//“ und dem nächsten „/“ (oder dem Ende der Adresse). Davon zählen, von rechts gelesen, die Endung und der Name direkt davor. Bei login.musterbank.de ist das musterbank.de. Die anderen gehören zu konto-check.xyz, musterbank-login.de und de-sicherheit.com, also zu Fremden.

### Eine Adresse beginnt mit https://. Was ist damit garantiert? (s2-https)

- **✓** Die Verbindung zu genau dieser Domain ist verschlüsselt
- – Die Webseite ist seriös und kein Betrug
- – Die Webseite ist frei von Schadsoftware
- – Eine Behörde hat die Webseite geprüft

*Thema:* Sicherheit · *Erklärung:* HTTPS verschlüsselt die Verbindung und stellt sicher, dass du wirklich mit der angezeigten Domain sprichst. Ob hinter der Domain ein ehrlicher Laden oder ein Betrüger steckt, sagt es nicht. Zertifikate gibt es kostenlos, auch Phishing-Seiten haben HTTPS.

### Welches ist ein typisches Warnzeichen für eine Phishing-Nachricht? (s2-phishing-merkmal)

- **✓** Zeitdruck, zum Beispiel „Ihr Konto wird in 24 Stunden gesperrt“
- – Die Nachricht kommt an einem Werktag
- – Die Nachricht ist auf Deutsch geschrieben
- – Die Nachricht hat keinen Anhang

*Thema:* Sicherheit · *Erklärung:* Phishing arbeitet mit Druck: Angst, Eile, Belohnung. Wer gehetzt wird, prüft weniger genau. Banken und seriöse Shops fordern dich nicht per Link in einer Mail oder SMS auf, dich sofort anzumelden oder Konto- und Zugangsdaten zu bestätigen.

### Du bekommst eine SMS „deiner Bank“ mit einem Link, um das Konto zu entsperren. Was ist am sichersten? (s2-phishing-reaktion)

- **✓** Den Link nicht öffnen, sondern die Banking-App oder die bekannte Adresse selbst aufrufen
- – Den Link öffnen, aber nichts eingeben
- – Auf die SMS antworten und fragen, ob sie echt ist
- – Den Link öffnen, wenn er mit https beginnt

*Thema:* Sicherheit · *Erklärung:* Der sichere Weg führt nie über den Link in der Nachricht, sondern über einen Weg, den du selbst kennst. Gibt es wirklich ein Problem, siehst du es dort auch. Eine Antwort landet beim Absender, also womöglich beim Betrüger, und https sagt nichts über die Echtheit.

### Warum sind Sicherheitsupdates wichtig? (s2-updates)

- **✓** Sie schließen bekannte Lücken, die Angreifer sonst ausnutzen
- – Sie machen das Gerät vor allem schneller
- – Sie bringen nur neue Funktionen
- – Sie löschen alte Dateien, um Platz zu schaffen

*Thema:* Sicherheit · *Erklärung:* Sobald ein Update erscheint, können Angreifer daraus ablesen, welche Lücke geschlossen wurde, und suchen gezielt nach Geräten ohne Update. Je länger man wartet, desto größer das Risiko.

### Die 3-2-1-Regel für Backups: Wie viele Kopien deiner Daten sollen es insgesamt sein? (s2-backup-321)

- Lösung: **3** Kopien

*Thema:* Sicherheit · *Erklärung:* 3 Kopien (das Original mitgezählt), auf 2 verschiedenen Speichermedien, davon 1 außer Haus. So überstehen die Daten einen Defekt, einen Diebstahl oder einen Wohnungsbrand.

### Warum sollte mindestens eine Sicherungskopie vom Computer getrennt aufbewahrt werden? (s2-backup-getrennt)

- **✓** Erpressungssoftware verschlüsselt sonst auch die angeschlossenen Sicherungen
- – Weil USB-Festplatten sonst überhitzen
- – Weil Backups sonst doppelt so viel Platz brauchen
- – Weil das Betriebssystem keine zwei Laufwerke gleichzeitig verwalten kann

*Thema:* Sicherheit · *Erklärung:* Erpressungssoftware (Ransomware) verschlüsselt alles, was sie erreicht, auch dauerhaft angeschlossene Laufwerke. Eine getrennte Kopie (offline) ist für sie unerreichbar, solange sie nicht angeschlossen ist. Deshalb die Festplatte nach dem Sichern wieder abstecken.

### Ordne die Verbindungsarten zu. (s2-verbindungsarten)

- WLAN ↔ Funknetz des Routers im Haus
- LAN-Kabel ↔ kabelgebundene Verbindung im Heimnetz
- Mobilfunk (4G/5G) ↔ Internet über die Funkmasten des Anbieters
- Bluetooth ↔ Funk auf kurze Distanz, z. B. für Kopfhörer

*Thema:* Netzwerk · *Erklärung:* WLAN und LAN verbinden Geräte im Heimnetz, das per Router am Internet hängt. Mobilfunk geht direkt über den Anbieter ins Internet. Bluetooth verbindet Geräte meist nur über wenige Meter miteinander.

