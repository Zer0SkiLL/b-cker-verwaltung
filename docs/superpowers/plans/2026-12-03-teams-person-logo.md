# Teams auf der Personenseite und Logo – Plan

**Spec:** `docs/superpowers/specs/2026-12-03-teams-person-logo-design.md`

**Review Focus:** Ungespeicherte Eingaben bleiben erhalten; Fehler beim Schreiben wird angezeigt und die Auswahl bleibt; keine freien Teams; nur lesend.

- [x] **1. Teams:** `ui/src/components/TeamAssignments.svelte` mit `{ personId: number; assigned: PersonDetail['teams']; teams: Team[]; readOnly: boolean }`. Zuerst `TeamAssignments.test.ts` und `PersonDetail.test.ts`, dann einbauen in `PersonDetail.svelte`.
- [x] **2. Logo:** `ui/src/assets/obc-logo.png`, `Sidebar.svelte`; zuerst `Sidebar.test.ts` anpassen.
- [x] **3. Handbuch:** Kapitel 12 (Teams). Bildschirmfotos per Workflow, sobald der Branch auf GitHub ist.
- [x] **4. Prüfen:** Vitest, svelte-check, Skript-Tests, Ansicht im Browser.
