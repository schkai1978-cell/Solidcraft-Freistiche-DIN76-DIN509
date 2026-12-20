# DIN 76 Freistich für SolidCraft

Ein SolidCraft-Plugin, das einen **Gewindefreistich nach DIN 76-1:2025-10** in ein Bauteil schneidet:

- **Form A / B** für Außengewinde (Bolzen, Schaft am Bund)
- **Form C / D** für Innengewinde (Gewindebohrung am Bohrungsgrund oder Absatz)

Du wählst nur die Gewindefläche und die Fläche, an der das Gewinde endet. Durchmesser, Steigung,
Innen/Außen und die Maße aus der Norm ermittelt das Plugin selbst.

![Screenshot](docs/screenshot.png)

## Installation

1. Lade `din76-freistich.zip` unter **Releases** herunter.
2. Wähle in SolidCraft (Desktop) **Einstellungen > Plugins > Plugin installieren…** und dann die ZIP-Datei.
3. Im Ribbon erscheint unter **Model** die Schaltfläche **DIN 76 Freistich**.

Das Plugin braucht keine Dateien, Ordner oder besonderen Berechtigungen.

## Bedienung

1. Klicke auf **DIN 76 Freistich**.
2. **Gewindefläche**: Wähle die zylindrische Fläche des Gewindes, also die Außenseite des Bolzens
   oder die Wand der Bohrung.
3. **Bund / Endfläche**: Wähle die ebene Fläche, an der das Gewinde endet: die Schulter am Bolzen,
   den Bohrungsgrund oder einen Absatz in der Bohrung. Sie muss senkrecht zur Gewindeachse stehen
   und am selben Körper liegen.
4. Einstellungen:

| Feld | Bedeutung |
|---|---|
| **Form** | *Regelfall* (A außen, C innen) oder *kurz* (B außen, D innen) |
| **Steigung P** | `auto` nimmt die Regelgewinde-Steigung zum Durchmesser. Für Feingewinde die Steigung wählen (0,2 bis 6 mm). |
| **Bohrung gezeichnet mit** | Nur für Innengewinde: `automatisch erkennen`, `Nenn-Ø D` oder `Kernloch-Ø` |

5. Klicke auf **Freistich erstellen**.

Das Ergebnis ist eine normale **Rotation (Schnitt)** mit Skizze in der Zeitleiste, zum Beispiel
*Freistich DIN 76-A M10x1.5*. Du kannst sie wie jedes andere Feature bearbeiten, unterdrücken
oder löschen.

## Was das Plugin berechnet

- **Innen oder außen** wird an der Flächennormale der Gewindefläche erkannt.
- **Nenndurchmesser**: Bei Außengewinden ist es der Ø der Fläche. Eine Gewindebohrung darf mit
  Nenn-Ø oder mit Kernloch-Ø (D − 1,0825·P bis D − P) gezeichnet sein. Bei Feingewinde wird der
  Nenn-Ø gerundet (auf 0,1 mm unter 5 mm, sonst auf 0,5 mm).
- **Normwerte** aus Tabelle 1 (außen) bzw. Tabelle 2 (innen): g1 min, g2 max, Radius r und
  Freistich-Ø dg.
- **Profil**: Die Grundlänge ist g1 min, mit dem Radius r am Bund. Die Flanke steht unter 30° und
  wird nur steiler, wenn der Freistich sonst länger als g2 max würde. Bei Innengewinden wird die
  Bohrung über die Freistichbreite auf den Nenn-Ø D aufgeweitet.

## Prüfungen und Fehlermeldungen

Das Plugin bricht mit einer Meldung am betroffenen Feld ab, wenn:

- die Gewindefläche nicht zylindrisch ist oder die Endfläche nicht eben ist oder nicht senkrecht
  zur Achse steht
- die beiden Flächen an verschiedenen Körpern liegen
- hinter der Endfläche kein Material ist (außen: der Bund ist nicht größer als der Gewinde-Ø;
  innen: es ist kein Bohrungsgrund oder Absatz gewählt)
- der Schaft bzw. die Bohrung kürzer als der Freistich oder die Wand zu dünn ist
- der Ø kein Regelgewinde ist und keine Steigung gewählt wurde

## Grenzen

- Regelgewinde M1 bis M68 werden automatisch erkannt, Steigungen von 0,2 bis 6 mm.
- Das Plugin läuft nicht von selbst neu. Wenn du den Durchmesser später änderst, lösche den
  Freistich und erstelle ihn neu.

## Aus dem Quellcode bauen

Das Plugin ist in Rust geschrieben (`src/lib.rs`, Schnittstelle in `wit/plugin.wit`):

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
```

Kopiere danach die `.wasm`-Datei aus `target/wasm32-unknown-unknown/release/` als
`din76-freistich.wasm` neben `plugin.json` und packe beide in eine ZIP-Datei.

## Kompatibilität

Benötigt SolidCraft **x.xx** oder neuer (Plugin-Schnittstelle `commands@0.2`).

## Lizenz

MIT, siehe [LICENSE](LICENSE).

Die Maße stammen aus DIN 76-1:2025-10. Das Plugin ersetzt nicht die Norm. Prüfe kritische
Bauteile anhand der Originalnorm.
