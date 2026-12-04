import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { vi } from 'vitest';
import SearchSelect from './SearchSelect.svelte';

const options = [
  { id: 1, name: 'Anna Beispiel' },
  { id: 2, name: 'Bruno Beck' },
  { id: 3, name: 'Beat Brot' },
];

function setup(extra: { value: string; label: string }[] = []) {
  const onchange = vi.fn();
  render(SearchSelect, { id: 'p', label: 'Person', options, value: '', extra, onchange });
  return { onchange, input: screen.getByRole('combobox', { name: 'Person' }) };
}

test('Tippen filtert nach Namensteilen, Enter wählt', async () => {
  const user = userEvent.setup();
  const { onchange, input } = setup();
  await user.type(input, 'br');
  expect(screen.getAllByRole('option').map((o) => o.textContent)).toEqual(['Bruno Beck', 'Beat Brot']);
  await user.keyboard('{ArrowDown}{Enter}');
  expect(onchange).toHaveBeenLastCalledWith('3');
  expect(input).toHaveValue('Beat Brot');
  expect(screen.queryByRole('listbox')).not.toBeInTheDocument();
});

test('Klick auf einen Eintrag wählt ihn', async () => {
  const user = userEvent.setup();
  const { onchange, input } = setup();
  await user.click(input);
  await user.click(screen.getByRole('option', { name: 'Anna Beispiel' }));
  expect(onchange).toHaveBeenLastCalledWith('1');
});

test('ohne Treffer ein Hinweis; Zusatzeinträge bleiben sichtbar', async () => {
  const user = userEvent.setup();
  const { onchange, input } = setup([{ value: 'new', label: '+ Neue Person anlegen…' }]);
  await user.type(input, 'xyz');
  expect(screen.getByText('Keine Treffer')).toBeInTheDocument();
  await user.click(screen.getByRole('option', { name: '+ Neue Person anlegen…' }));
  expect(onchange).toHaveBeenLastCalledWith('new');
});

test('Escape schliesst und stellt die bisherige Auswahl wieder her', async () => {
  const user = userEvent.setup();
  const onchange = vi.fn();
  render(SearchSelect, { id: 'p', label: 'Person', options, value: '2', onchange });
  const input = screen.getByRole('combobox', { name: 'Person' });
  expect(input).toHaveValue('Bruno Beck');
  await user.clear(input);
  await user.type(input, 'an');
  await user.keyboard('{Escape}');
  expect(input).toHaveValue('Bruno Beck');
  expect(onchange).not.toHaveBeenCalled();
});

test('Einträge mit Abschnitt bekommen je eine Überschrift', async () => {
  const user = userEvent.setup();
  render(SearchSelect, {
    id: 's', label: 'Wahl',
    options: [
      { id: 1, name: 'Anna', section: 'Personen' },
      { id: 2, name: 'Beat', section: 'Personen' },
      { id: 3, name: 'Team: GV', section: 'Teams' },
    ],
  });
  await user.click(screen.getByRole('combobox'));
  expect(screen.getAllByText('Personen')).toHaveLength(1);
  expect(screen.getByText('Teams')).toBeInTheDocument();
  expect(screen.getAllByRole('option')).toHaveLength(3);
});
