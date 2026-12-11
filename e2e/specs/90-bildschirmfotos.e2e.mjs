// Bildschirmfotos fürs Handbuch (docs/handbuch/bilder), mit den Beispieldaten.
// Erzeugte Bilder: adressen, adressen-filter, adressen-gruppe-speichern, neuer-betrieb, betrieb, betrieb-mails,
// betrieb-offiziell, betrieb-provisorisch, betrieb-ausgetreten, person, gruppen, gruppe-empfaenger, teams, termine,
// einstellungen-doppelte, personen-zusammenfuehren, einstellungen-labels,
// einstellungen-kategorien, einstellungen-sicherung, einstellungen-import, einstellungen-export,
// einstellungen-ueber, einstellungen-aufbewahrung, problem-melden, hilfe, hilfe-suche,
// import-abgleich (nur mit EXPERTENLISTE, siehe unten), import-vorschau, import-hinweise
// (zuletzt: wechselt auf eine neue, leere Datei).
// Blaue Markierungen: Nummern entsprechen den Schritten im Handbuchtext, Rahmen heben hervor.
// Die Seiten werden nur angesehen, nicht gespeichert: die Beispieldaten bleiben unverändert.
import { join, resolve } from 'node:path';
import { mkdirSync } from 'node:fs';
import { clickButton, goTo } from './helpers.mjs';
import { befehl, dateiVorbereiten, entfernen, markieren } from './markierungen.mjs';

const OUT = resolve(import.meta.dirname, '..', '..', 'docs', 'handbuch', 'bilder');
mkdirSync(OUT, { recursive: true });

async function shot(name) {
  await browser.pause(600); // Ladeanzeigen und Übergänge abwarten
  await browser.saveScreenshot(join(OUT, `${name}.png`));
  await entfernen();
}

// Zeile über die Spalte „Name“ finden (der Betriebsname steht auch bei dessen Personen).
const row = (name) => $(`//tr[td[2][normalize-space()="${name}"]]`);

async function openRow(text) {
  await goTo('Adressen');
  // Die Zelle anklicken (eine ganze Tabellenzeile gilt im WebDriver nicht als klickbar).
  const cell = await $(`//tr[td[2][normalize-space()="${text}"]]/td[2]`);
  await cell.waitForDisplayed();
  await cell.scrollIntoView();
  await cell.click();
  await (await $(`h1=${text}`)).waitForDisplayed();
}

/** Scrollt einen Abschnitt (Überschrift h2) an den oberen Rand, z.B. „Personen“. */
async function scrollToSection(title) {
  const heading = await $(`h2=${title}`);
  await heading.waitForDisplayed();
  await browser.execute((el) => el.scrollIntoView({ block: 'start' }), heading);
}

async function settingsTab(name) {
  await goTo('Einstellungen');
  await clickButton(name);
}

describe('Bildschirmfotos', () => {
  it('Adressen', async () => {
    await (await $('h1=Adressen')).waitForDisplayed();
    await (await row('Bäckerei Muster AG')).waitForDisplayed();
    await shot('adressen');
  });

  it('Adressen nach Label gefiltert', async () => {
    await (await $('summary*=Labels')).click();
    await (await $('label*=provisorisch')).click();
    await (await row('Bäckerei Neuanfang')).waitForDisplayed();
    await markieren('summary*=Labels');
    await markieren('label*=provisorisch');
    await shot('adressen-filter');
    await (await $('summary*=Labels')).click(); // Auswahl zuklappen, sonst verdeckt sie das Namensfeld
    await clickButton('Als Gruppe speichern');
    await (await $('input[placeholder="Name der Gruppe"]')).setValue('Provisorische Mitglieder');
    await markieren('input[placeholder="Name der Gruppe"]', { nummer: 3 });
    await markieren('button=Speichern');
    await shot('adressen-gruppe-speichern');
    await clickButton('Abbrechen');
    await (await $('button=Filter zurücksetzen')).click();
  });

  it('Neuer Betrieb (Formular)', async () => {
    await goTo('Adressen');
    await clickButton('Neuer Betrieb');
    await (await $('#org-name')).waitForDisplayed();
    await markieren('#org-name', { nummer: 2 });
    await shot('neuer-betrieb');
  });

  it('Betriebe', async () => {
    await openRow('Bäckerei Muster AG');
    await shot('betrieb');
    await scrollToSection('Weitere Mails');
    await markieren('h2=Weitere Mails');
    await shot('betrieb-mails');
    await scrollToSection('Personen');
    await shot('betrieb-offiziell');
    await openRow('Bäckerei Neuanfang');
    await scrollToSection('Personen');
    await shot('betrieb-provisorisch');
    await openRow('Bäckerei Abschied');
    await scrollToSection('Personen');
    await shot('betrieb-ausgetreten');
  });

  it('Person', async () => {
    await openRow('Anna Muster');
    await shot('person');
  });

  it('Gruppen und Teams', async () => {
    await goTo('Gruppen');
    await (await $('button=Lehrbetriebe')).waitForDisplayed();
    await shot('gruppen');
    await (await $('//tr[.//button[normalize-space()="Lehrbetriebe"]]//button[normalize-space()="Empfänger…"]')).click();
    await (await $('h2*=Empfänger festlegen')).waitForDisplayed();
    await shot('gruppe-empfaenger');
    await clickButton('Später');
    await goTo('Teams');
    await clickButton('Prüfungsexperten (4)');
    await (await $('h2=Prüfungsexperten')).waitForDisplayed();
    await shot('teams');
  });

  it('Termine', async () => {
    await goTo('Termine');
    const year = await $('#appt-year');
    await year.waitForDisplayed();
    await year.selectByAttribute('value', '2027');
    // Die Liste ist nach Gruppen gegliedert (Vorstand, LAP; die Gruppe wird beim Übertragen mitgenommen).
    await (await $('//button[contains(@class, "group-head")][contains(normalize-space(), "Vorstand")]')).waitForDisplayed();
    // Der Eintrag zeigt „Datum · Name“; die Vorstandssitzung März 2027 ist aus 2026 übertragen und hat Teilnehmer mit ersten Einladungen.
    const entry = await $('//button[contains(normalize-space(), "Vorstandssitzung März")]');
    await entry.waitForClickable();
    await entry.click();
    await (await $('h3=Teilnehmer')).waitForDisplayed();
    await shot('termine');
  });

  it('Doppelte Personen', async () => {
    await settingsTab('Doppelte Personen');
    await (await $('strong=Anna Muster')).waitForDisplayed();
    await shot('einstellungen-doppelte');
    await clickButton('Zusammenführen…');
    await (await $('h2=Personen zusammenführen')).waitForDisplayed();
    await shot('personen-zusammenfuehren');
    await clickButton('Abbrechen');
  });

  it('Einstellungen', async () => {
    await settingsTab('Listen und Labels');
    await (await $('strong=Aufnahme')).waitForDisplayed();
    await shot('einstellungen-labels');
    await clickButton('Mitgliederkategorien');
    await shot('einstellungen-kategorien');
    await settingsTab('Datensicherung');
    await markieren('button=Datensicherung', { nummer: 1 });
    await markieren('button=Zweiten Ort wählen…', { nummer: 2 });
    await markieren('button=Jetzt sichern', { nummer: 3 });
    await shot('einstellungen-sicherung');
    await scrollToSection('Aufbewahrung');
    await (await $('#ret-intervalMinutes')).waitForDisplayed();
    await shot('einstellungen-aufbewahrung');
    await settingsTab('Excel-Import');
    await shot('einstellungen-import');
    await settingsTab('Gesamtexport');
    await shot('einstellungen-export');
    await settingsTab('Über das Programm');
    await markieren('button*=Nach Updates suchen');
    await shot('einstellungen-ueber');
  });

  it('Problem melden', async () => {
    await goTo('Adressen');
    await clickButton('Problem melden');
    const field = await $('#report-description');
    await field.waitForDisplayed();
    await field.setValue('Beispiel: Beim Speichern erschien eine Fehlermeldung');
    await markieren('//nav//button[normalize-space()="Problem melden"]', { nummer: 1 });
    await markieren('#report-description', { nummer: 2 });
    await markieren('button=Bericht kopieren', { nummer: 3 });
    await shot('problem-melden');
    await clickButton('Schliessen');
  });

  it('Hilfe-Seitenleiste', async () => {
    await goTo('Adressen');
    await (await $('button[aria-label="Hilfe"]')).click();
    await (await $('section[aria-label="Hilfe"]')).waitForDisplayed();
    await markieren('main button[aria-label="Hilfe"]');
    await shot('hilfe');
    await (await $('input[placeholder="Im Handbuch suchen"]')).setValue('Austritt');
    await shot('hilfe-suche');
    // Esc im Suchfeld leert zuerst die Suche, das zweite schliesst die Hilfe.
    await browser.keys('Escape');
    await browser.keys('Escape');
    await (await $('section[aria-label="Hilfe"]')).waitForDisplayed({ reverse: true });
  });

  it('Excel-Import: Personen hinzufügen, Abgleich', async function () {
    // Pfad der fiktiven Expertenliste (musterliste.rs erzeugt expertenliste.xlsx); ohne ihn wird das Motiv ausgelassen.
    const liste = process.env.EXPERTENLISTE;
    if (!liste) return this.skip();
    await dateiVorbereiten(liste);
    await settingsTab('Excel-Import');
    await clickButton('1. Excel-Datei wählen…');
    // Die Beispieldaten sind nicht leer: „Personen hinzufügen“ ist vorgewählt, der Abgleich erscheint von selbst.
    const abgleich = await $('h3*=3. Abgleich');
    await abgleich.waitForDisplayed({ timeout: 15000, timeoutMsg: 'Der Abgleich erschien nicht' });
    await browser.execute((el) => el.scrollIntoView({ block: 'start' }), abgleich);
    await markieren('h3*=3. Abgleich', { nummer: 3 });
    await markieren('button=Alle zusammenführen', { nummer: 4 });
    await shot('import-abgleich');
  });

  it('Excel-Import mit der Musterliste', async () => {
    const liste = process.env.MUSTERLISTE;
    const leer = process.env.LEERE_DB;
    if (!liste || !leer) throw new Error('MUSTERLISTE und LEERE_DB fehlen (siehe Workflow).');
    // Import geht nur in eine leere Datei: neue Datei anlegen, Dateiauswahl vorbeantworten.
    const result = await befehl('create_file', { path: leer });
    if (result?.fehler) throw new Error(result.fehler);
    await dateiVorbereiten(liste);
    await settingsTab('Excel-Import');
    await clickButton('1. Excel-Datei wählen…');
    await browser.waitUntil(
      async () => (await $('strong*=Zeilen →').isDisplayed()) || (await $('.form-error').isDisplayed()),
      { timeout: 15000, timeoutMsg: 'Weder Vorschau noch Fehlermeldung erschienen' },
    );
    const problem = await $('.form-error');
    if ((await problem.isDisplayed()) && !(await $('strong*=Zeilen →').isDisplayed())) {
      throw new Error(`Import-Seite meldet: ${await problem.getText()}`);
    }
    await markieren('button=1. Excel-Datei wählen…', { nummer: 1 });
    await markieren('summary*=Spalten zuordnen', { nummer: 2 });
    await markieren('strong*=Zeilen →', { nummer: 3 });
    await markieren('button=Vorschau als Excel speichern…', { nummer: 5 });
    await markieren('button=Übernehmen', { nummer: 6 });
    await shot('import-vorschau');
    await (await $('label*=Nur mit Hinweisen')).click();
    const vorschau = await $('h3=Vorschau');
    await browser.execute((el) => el.scrollIntoView({ block: 'start' }), vorschau);
    await markieren('label*=Nur mit Hinweisen', { nummer: 4 });
    await shot('import-hinweise');
  });
});
