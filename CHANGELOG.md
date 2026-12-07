# Changelog

## 0.0.1 (not released)
- Read-only structure reader: trait `UiTree`, token `Read`, AT-SPI adapter, read spike.
- Tokens come from a `Profile` (`session`, `sealed`); what is read per role is data. One handle (`UiConn`) per session
  that owns and closes the connection. `Limits` with a deadline, checked before each child is described. Wider lint
  deny list with a proof that it bites.
