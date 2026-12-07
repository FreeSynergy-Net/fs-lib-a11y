# fs-lib-a11y

Liest die Struktur des Fensters **eines** fremden Programms ueber seinen Barrierefreiheits-Baum: Rollen, und Namen nur
dort, wo ein Name Struktur ist (Menueleiste, Menue, Menueeintrag, Knopf, Werkzeugleiste, Dialog). Englisch:
[README.md](README.md).

Pattern: Strategy (Trait `UiTree`, je Plattform ein Objekt in der registry von `fs-kernel-registry`) + Capability object
(Token `Read`).

## Benutzung
`with_session` bindet eine Sitzung an ein Programm. Ein `Profile` gibt das Token `Read` aus; anders gibt es keines.
`UiTree::open` liefert einen Griff (`UiConn`), dem die Verbindung gehoert und der sie beim Verwerfen schliesst. `walk`
liest den Baum innerhalb von `Limits` (Tiefe, Knoten, Frist; die Frist wird zwischen den Knoten geprueft).

## Profile
Was von einer Rolle gelesen wird, steht als Daten im Profil, nicht als Code:
- `Profile::session()`: Namen von Menueleisten, Menues, Menueeintraegen, Knoepfen, Werkzeugleisten und Dialogen.
- `Profile::sealed()`: dasselbe, dazu Namen von Reitern, Listen- und Baumeintraegen. Fuer Laeufe mit Wegwerf-Testprofil
  und sample data. Die library prueft nicht, ob ein Lauf abgeschottet ist: wer das Profil waehlt, steht dafuer ein.

Kein Profil liest ein Passwortfeld. Profile werden noch nicht gespeichert und sind nicht einstellbar.

## Was es nicht tut
Keine Aktionen, keine Eingabe, kein Fokus, kein Text, keine Werte oder Beschreibungen, keine Bildpunkte, keine
Speicherung. Nichts unterhalb eines Passwortfelds; vom Feld selbst nur die Lage (zum Schwaerzen). Fenstertitel gelten
als Inhalt, Reiternamen auch, ausser im Profil `sealed`. Nichts unterhalb eines Knotens, dessen Rolle nicht lesbar ist.

## Plattformen
- Linux: AT-SPI ueber `atspi-proxies` / `atspi-common` 0.14.0 (gepinnt, umhuellt, unveraendert), auf einer
  Bus-Adresse, die der Aufrufer uebergibt. Die library fragt nie einen Sitzungsbus.
- Windows und macOS: noch kein Adapter; das crate baut und `backends()` ist leer.

## Grenzen (ehrlich)
- Die Pruefungen schuetzen vor unseren eigenen Fehlern, nicht vor einem anderen Prozess desselben Benutzers.
- Zeigt ein Programm Inhalte als Menueeintrag (zuletzt geoeffnet) oder im Dialogtitel, stehen sie auch hier: Programme
  nur mit Testprofil und sample data lesen.
- Objekte, die ein Programm aus einem anderen Prozess einbettet, werden uebersprungen.
- `clippy.toml` ist eine von Hand geschriebene Verbotsliste gegen eigene Fehler, keine vollstaendige Positivliste.

## Lese-Spike
`examples/fs-a11y-read.rs` gibt den Baum eines Prozesses aus. Ausserhalb des abgeschotteten Laufs verweigert er sich
(eine Heuristik gegen Versehen).

Mit Hilfe von Claude (KI) gebaut. Lizenz: MIT OR Apache-2.0.
