import { render, screen } from '@testing-library/svelte';
import { vi } from 'vitest';
import type { PersonAppointment } from '../lib/types';

vi.mock('../lib/api', () => ({ personAppointments: vi.fn(), sessionInfo: vi.fn(async () => null) }));
vi.mock('../lib/router', () => ({ navigate: vi.fn() }));

import * as api from '../lib/api';
import { bumpData } from '../lib/session';
import PersonAppointments from './PersonAppointments.svelte';

function entry(id: number, name: string): PersonAppointment {
  return {
    appointment: {
      id, year: 2027, name, kind_id: null, date: '2027-03-14', time_from: null, time_to: null, all_day: false,
      recurring: false, location: null, reservation_confirmed: false, notes: null, copied_from_id: null, group_name: null, end_date: null,
    },
    kindName: null,
    participant: { id, appointment_id: id, person_id: 1, person_name: 'Anna', invited: true, attended: false, fee_paid: false, minutes_sent: false },
  };
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((r) => (resolve = r));
  return { promise, resolve };
}

beforeEach(() => vi.clearAllMocks());

test('zeigt die Termine der Person unter der Überschrift „Termine“', async () => {
  vi.mocked(api.personAppointments).mockResolvedValue([entry(1, 'Prüfung Herbst')]);
  render(PersonAppointments, { personId: 1 });
  expect(await screen.findByText('Prüfung Herbst')).toBeInTheDocument();
  expect(screen.getByRole('heading', { name: 'Termine' })).toBeInTheDocument();
});

test('bei einem Fehler steht die Überschrift „Termine“ über der Fehlermeldung', async () => {
  vi.mocked(api.personAppointments).mockRejectedValue(new Error('Termine nicht lesbar'));
  render(PersonAppointments, { personId: 1 });
  const message = await screen.findByText('Termine nicht lesbar');
  const heading = screen.getByRole('heading', { name: 'Termine' });
  expect(heading.compareDocumentPosition(message) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});

test('eine späte, veraltete Antwort überschreibt die neuere nicht', async () => {
  const slow = deferred<PersonAppointment[]>();
  vi.mocked(api.personAppointments).mockReturnValueOnce(slow.promise);
  vi.mocked(api.personAppointments).mockResolvedValueOnce([entry(2, 'Neuer Stand')]);
  render(PersonAppointments, { personId: 1 });
  bumpData();
  expect(await screen.findByText('Neuer Stand')).toBeInTheDocument();
  slow.resolve([entry(1, 'Alter Stand')]);
  await Promise.resolve();
  await Promise.resolve();
  expect(screen.queryByText('Alter Stand')).not.toBeInTheDocument();
  expect(screen.getByText('Neuer Stand')).toBeInTheDocument();
});
