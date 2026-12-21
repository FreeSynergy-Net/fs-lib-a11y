# Open work – fs-lib-a11y

Open items for this repo. Done = tick the line in the same commit that does the work.

- [ ] 21.12. Accessibility read library · the R2 fix is green but parked; the registry version of fs-kernel-registry (M2) still needs a pin, then the A-4 walker
- [ ] 21.12. Accessibility-read branch needs a yes before the next package · Branch unreviewed; predecessor got a no; the next package starts only after a yes (decision needed)
- [ ] 21.12. Actions trait with tokens for menus and navigation · Open menus, navigate, leave dialogs only by cancel, close or escape; tokens only from the command handler
- [ ] 21.12. Adapter is stateful with one registry trait · design deviation from the pattern rule, named in the header; record it
- [ ] 21.12. Check the executable path of a sandboxed child process · Open: whether the executable of a sandbox child is readable; package and app-image installs return unknown
- [ ] 21.12. Deadline checked only between nodes · one node can overrun the deadline (each call has a 5-second timeout); the application search is not bounded
- [ ] 21.12. Design decision file for accessibility input not found · no separate decision record for the sandbox and accessibility approach exists (plan lives in the decision text)
- [ ] 21.12. Not yet checked on Windows and with real dialogs · no run on Windows, no other language than English, no real password field or dialog, no timing per walk
- [ ] 21.12. Other reference programs for menus and dialogs not tested · merkuro, korganizer, gnome-calendar, gthumb and f3d were not walked
- [ ] 21.12. Pixel alignment test for blackening per toolkit · GTK3, GTK4 and Qt; scale 1 and 2; popup windows; must be green before the security review
- [ ] 21.12. Profiles are constants without a store · no store and no public constructor yet
- [ ] 21.12. Raw action names and popups not read · the action proxy is banned for now; the navigation work lifts the ban for one act place; raw names and popups are not read yet
- [ ] 21.12. Roles of menus differ per toolkit · Merkuro top menus have role "menu bar", Qt menu bar entries are "menu item" with a popup child, GTK4 password entry roles unknown; the navigation rules must cover them
- [ ] 21.12. Sealed profile not bound to the sandbox · any caller can pick the sealed profile and get the tab and row names; navigation capability comes with A-4
- [ ] 21.12. Sealed profile not run against a real program · only the test counterpart was run
- [ ] 21.12. Windows UI Automation adapter · Card; no Windows accessibility adapter yet
- [ ] 21.12. Work packages E2 and E3 (walk and picture) · not started at the A-0 check; the walk is work package A-4
- [ ] 21.12. Lib for accessibility pin to the registry version · The accessibility lib pins a git version of the registry crate from an unmerged branch; replace it with the registry version before landing.
- [ ] 21.12. Replace the address-of-real-session string check with a capability · a string check cannot tell the sandbox from the real session; use the sealed-run capability
- [ ] 21.12. Escape key to leave dialogs · the accessibility interface has no Escape and a general keyboard injector stays banned; if wanted, a separate dismiss object only in the sealed profile (decision needed)
- [ ] 21.12. GTK4 menus need a rule for toggle buttons · GTK4 menus show as toggle buttons under a button of the same name, so the rule "never a button" would forbid every GTK4 menu; settle it as profile data (decision needed)
- [ ] 21.12. Own deny-list file before release · the library uses the central deny file; add an own file with advisories and wrapper bans
- [ ] 21.12. Tests still missing before A-4 · API snapshot, method list generated from rustdoc, token issuance test and the wrong-session test
