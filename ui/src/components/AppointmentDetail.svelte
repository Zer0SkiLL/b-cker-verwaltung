<script lang="ts">
  import AppointmentChecks from './AppointmentChecks.svelte';
  import AppointmentMails from './AppointmentMails.svelte';
  import ParticipantAdd from './ParticipantAdd.svelte';
  import ParticipantTable from './ParticipantTable.svelte';
  import * as api from '../lib/api';
  import {
    errorField,
    formFrom,
    inputFromAppointment,
    inputFromForm,
    type AppointmentForm,
    type FormErrors,
  } from '../lib/appointmentForm';
  import { STANDARD_KIND } from '../lib/appointments';
  import { confirmAction } from '../lib/desktop';
  import { dataVersion, runWrite } from '../lib/session';
  import type { Appointment, AppointmentDetail, LookupUsage } from '../lib/types';

  let { id, readOnly, ondeleted }: { id: number; readOnly: boolean; ondeleted: () => void } = $props();

  let detail = $state<AppointmentDetail | null>(null);
  let form = $state<AppointmentForm | null>(null);
  let kinds = $state<LookupUsage[]>([]);
  let groupNames = $state<string[]>([]);
  let errors = $state<FormErrors>({});
  let loadError = $state<string | null>(null);
  let seq = 0;
  let errorGen = 0;
  // Stand des Servers: Formular beim letzten Laden und zuletzt gesendete Angaben.
  let loaded: AppointmentForm | null = null;
  let lastSent = '';

  /** Nur unberührte Felder übernehmen den neuen Stand; Eingaben in Arbeit bleiben. */
  function merge(current: AppointmentForm | null, old: AppointmentForm | null, next: AppointmentForm): AppointmentForm {
    if (!current || !old) return next;
    const out: Record<string, string | boolean> = { ...next };
    for (const key of Object.keys(next) as (keyof AppointmentForm)[]) {
      if (current[key] !== old[key]) out[key] = current[key];
    }
    return out as unknown as AppointmentForm;
  }

  /** Ein Fehler bleibt stehen, solange sein Feld noch Eingaben enthält, die nicht gespeichert sind. */
  function unsavedErrors(old: FormErrors, current: AppointmentForm, saved: AppointmentForm): FormErrors {
    const differs = (...keys: (keyof AppointmentForm)[]) => keys.some((k) => current[k] !== saved[k]);
    const out: FormErrors = {};
    if (old.name && differs('name')) out.name = old.name;
    if (old.date && differs('date')) out.date = old.date;
    if (old.endDate && differs('date', 'endDate')) out.endDate = old.endDate;
    if (old.time && differs('timeFrom', 'timeTo', 'allDay')) out.time = old.time;
    return out;
  }

  async function load(appointmentId: number) {
    const mine = ++seq;
    const gen = errorGen;
    try {
      const [d, k, g] = await Promise.all([
        api.appointmentDetail(appointmentId),
        api.listLookups('AppointmentKind'),
        api.appointmentGroupNames(),
      ]);
      if (mine !== seq) return;
      detail = d;
      kinds = k;
      groupNames = g;
      const fresh = formFrom(d.appointment);
      const merged = merge(form, loaded, fresh);
      form = merged;
      loaded = fresh;
      lastSent = JSON.stringify(inputFromAppointment(d.appointment));
      errors = gen === errorGen ? unsavedErrors(errors, merged, fresh) : errors;
      loadError = null;
    } catch (err) {
      if (mine === seq) loadError = (err as Error).message;
    }
  }

  $effect(() => {
    const current = id;
    void $dataVersion;
    load(current);
  });

  /** Setzt Felder, deren Speichern scheiterte, auf den Stand des Servers zurück. */
  function revert(keys: (keyof AppointmentForm)[]) {
    if (!form || !loaded) return;
    const next: Record<string, string | boolean> = { ...form };
    for (const key of keys) next[key] = loaded[key];
    form = next as unknown as AppointmentForm;
  }

  async function save(revertKeys: (keyof AppointmentForm)[] = []) {
    if (readOnly || !detail || !form) return;
    const result = inputFromForm(form);
    if (!result.ok) {
      errorGen++;
      errors = result.errors;
      return;
    }
    const sent = JSON.stringify(result.input);
    // Entspricht das Formular wieder dem gespeicherten Stand, gilt keine Meldung mehr.
    if (sent === lastSent) {
      errors = {};
      return;
    }
    const previous = lastSent;
    lastSent = sent;
    try {
      const saved = await runWrite(() => api.updateAppointment(id, result.input));
      errors = {};
      adoptSpelling(saved);
    } catch (err) {
      lastSent = previous;
      const message = (err as Error).message;
      errorGen++;
      errors = { [errorField(message)]: message };
      revert(revertKeys);
    }
  }

  /** Gibt es die Gruppe schon in anderer Schreibweise, gilt die bestehende; das Feld zeigt sie. */
  function adoptSpelling(saved: Appointment) {
    if (!form) return;
    const canonical = saved.group_name ?? '';
    const typed = form.group.trim();
    if (typed !== canonical && typed.toLowerCase() === canonical.toLowerCase()) {
      form = { ...form, group: canonical };
    }
  }

  async function toggleAllDay() {
    if (form?.allDay) form = { ...form, timeFrom: '', timeTo: '' };
    await save(['allDay', 'timeFrom', 'timeTo']);
  }

  async function remove() {
    if (!detail) return;
    if (!(await confirmAction(`Termin „${detail.appointment.name}“ löschen?`, 'Löschen'))) return;
    try {
      await runWrite(() => api.deleteAppointment(id));
      ondeleted();
    } catch (err) {
      errors = { general: (err as Error).message };
    }
  }
</script>

{#if loadError}<div class="form-error">{loadError}</div>{/if}
{#if detail && form}
  <div class="head">
    <h2>{detail.appointment.name}</h2>
    <span class="muted">{detail.kindName ?? STANDARD_KIND}{detail.appointment.recurring ? ' · repetitiv' : ''}</span>
  </div>
  <div class="fields" onfocusout={() => save()}>
    <div class="field wide">
      <label for="appt-name">Name</label>
      <input id="appt-name" bind:value={form.name} disabled={readOnly} />
      {#if errors.name}<span class="error">{errors.name}</span>{/if}
    </div>
    <div class="field">
      <label for="appt-kind">Art</label>
      <select id="appt-kind" bind:value={form.kindId} disabled={readOnly} onchange={() => save(['kindId'])}>
        <option value="">{STANDARD_KIND}</option>
        {#each kinds as k (k.value.id)}<option value={String(k.value.id)}>{k.value.name}</option>{/each}
      </select>
    </div>
    <div class="field">
      <label for="appt-group">Gruppe</label>
      <input id="appt-group" list="appt-group-names" bind:value={form.group} disabled={readOnly} autocomplete="off" />
      <datalist id="appt-group-names">
        {#each groupNames as g (g)}<option value={g}></option>{/each}
      </datalist>
    </div>
    <div class="field">
      <label for="appt-recurring" title="Wiederkehrende Termine kommen beim Übertragen ins nächste Jahr mit.">Repetitiv</label>
      <input id="appt-recurring" type="checkbox" bind:checked={form.recurring} disabled={readOnly} onchange={() => save(['recurring'])} />
    </div>
    <div class="field">
      <label for="appt-date">Datum</label>
      <input id="appt-date" bind:value={form.date} placeholder="TT.MM.JJJJ" inputmode="numeric" autocomplete="off" size="12" disabled={readOnly} />
      {#if errors.date}<span class="error">{errors.date}</span>{/if}
    </div>
    <div class="field">
      <label for="appt-end" title="Nur bei Terminen über mehrere Tage. Eingeordnet wird der Termin beim ersten Tag.">Letzter Tag</label>
      <input id="appt-end" bind:value={form.endDate} placeholder="TT.MM.JJJJ" inputmode="numeric" autocomplete="off" size="12" disabled={readOnly} />
      {#if errors.endDate}<span class="error">{errors.endDate}</span>{/if}
    </div>
    <div class="field">
      <label for="appt-from">Von</label>
      <input id="appt-from" bind:value={form.timeFrom} placeholder="HH:MM" size="6" disabled={readOnly || form.allDay} />
    </div>
    <div class="field">
      <label for="appt-to">Bis</label>
      <input id="appt-to" bind:value={form.timeTo} placeholder="HH:MM" size="6" disabled={readOnly || form.allDay} />
    </div>
    {#if errors.time}<span class="error full">{errors.time}</span>{/if}
    <div class="field">
      <label for="appt-allday">Ganztags</label>
      <input id="appt-allday" type="checkbox" bind:checked={form.allDay} disabled={readOnly} onchange={toggleAllDay} />
    </div>
    <div class="field wide">
      <label for="appt-location">Ort</label>
      <input id="appt-location" bind:value={form.location} disabled={readOnly} />
    </div>
    <div class="field">
      <label for="appt-reserved">Reservation bestätigt</label>
      <input id="appt-reserved" type="checkbox" bind:checked={form.reservationConfirmed} disabled={readOnly} onchange={() => save(['reservationConfirmed'])} />
    </div>
    <div class="field wide">
      <label for="appt-notes">Bemerkungen</label>
      <textarea id="appt-notes" rows="3" bind:value={form.notes} disabled={readOnly}></textarea>
    </div>
  </div>
  {#if errors.general}<div class="form-error">{errors.general}</div>{/if}

  <h3>Teilnehmer</h3>
  <ParticipantTable participants={detail.participants} {readOnly} />
  {#if !readOnly}<ParticipantAdd appointmentId={id} />{/if}

  <AppointmentChecks appointmentId={id} checks={detail.checks} {readOnly} />

  <h3>Mails</h3>
  <AppointmentMails appointmentId={id} />

  {#if !readOnly}
    <div class="toolbar footer"><button class="danger" onclick={remove}>Termin löschen</button></div>
  {/if}
{/if}

<style>
  .head { display: flex; align-items: baseline; gap: 0.75rem; }
  .head h2 { margin: 0; }
  .fields { display: flex; flex-wrap: wrap; gap: 0 1rem; align-items: flex-start; margin-top: 0.75rem; }
  .field.wide { flex: 1 1 100%; }
  .full { flex: 1 1 100%; }
  h3 { margin: 1.25rem 0 0.4rem; font-size: 0.95rem; }
  .footer { margin-top: 1.5rem; }
</style>
