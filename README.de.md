# fs-lib-a11y

Liest die Struktur des Fensters **eines** fremden Programms ueber seinen Barrierefreiheits-Baum: Rollen, und Namen nur
dort, wo ein Name Struktur ist (Menueleiste, Menue, Menueeintrag, Knopf, Werkzeugleiste, Dialog). Englisch:
[README.md](README.md).

Pattern: Strategy (Trait `UiTree`, je Plattform ein Objekt in der registry von `fs-kernel-registry`) + Capability object
(Token `Read`).

## Was es nicht tut
Keine Aktionen, keine Eingabe, kein Fokus, kein Text, keine Werte oder Beschreibungen, keine Bildpunkte, keine
Speicherung. Nichts unterhalb eines Passwortfelds; vom Feld selbst nur die Lage (zum Schwaerzen). Fenstertitel und
Reiternamen gelten als Inhalt.

## Plattformen
- Linux: AT-SPI ueber `atspi-proxies` / `atspi-common` 0.14.0 (gepinnt, umhuellt, unveraendert), auf einer
  Bus-Adresse, die der Aufrufer uebergibt. Die library fragt nie einen Sitzungsbus.
- Windows und macOS: noch kein Adapter; das crate baut und `backends()` ist leer.

## Grenzen (ehrlich)
- Die Pruefungen schuetzen vor unseren eigenen Fehlern, nicht vor einem anderen Prozess desselben Benutzers.
- Zeigt ein Programm Inhalte als Menueeintrag (zuletzt geoeffnet) oder im Dialogtitel, stehen sie auch hier: Programme
  nur mit Testprofil und sample data lesen.
- Objekte, die ein Programm aus einem anderen Prozess einbettet, werden uebersprungen.
- `atspi-common` 0.14.0 zieht `quick-xml` mit RUSTSEC-2026-0194 nur ueber einen Test- und Proc-Macro-Pfad (upstream
  behoben, noch nicht veroeffentlicht).

## Lese-Spike
`examples/fs-a11y-read.rs` gibt den Baum eines Prozesses aus. Ausserhalb des abgeschotteten Laufs verweigert er sich.

Mit Hilfe von Claude (KI) gebaut. Lizenz: MIT OR Apache-2.0.
