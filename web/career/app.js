'use strict';

const $ = id => document.getElementById(id);
let current = {state: null};
let busy = false;
let renderedSquad;

function renderSquad(squad) {
  $('squad').hidden = !squad;
  for (const id of ['move-from', 'move-to', 'swap']) $(id).disabled = busy;
  if (!squad || squad === renderedSquad) return;
  renderedSquad = squad;
  const from = $('move-from');
  const to = $('move-to');
  from.replaceChildren(new Option('Choose a player', ''));
  to.replaceChildren(new Option('Choose a place', ''));
  const rows = squad.map((player, index) => {
    const slot = index + 1;
    const place = `${slot <= 11 ? 'Starter' : 'Reserve'} ${slot}`;
    const row = document.createElement('tr');
    const label = `${place} · ${player?.name || 'Empty'}`;
    if (player) from.add(new Option(label, slot));
    to.add(new Option(label, slot));
    const availability = player ? (player.available ? 'Available' : 'Unavailable') : '—';
    for (const value of [place, player?.name || 'Empty', player?.position || '—', availability]) {
      row.insertCell().textContent = value;
    }
    return row;
  });
  $('squad-rows').replaceChildren(...rows);
}

function render() {
  const {state, result, rules} = current;
  $('open').disabled = busy;
  $('play').disabled = busy;
  $('career').hidden = !state;
  renderSquad(state?.squad);
  if (!state) return;
  $('club').textContent = state.club || 'Between clubs';
  $('season').textContent = state.season.join('–');
  $('week-number').textContent = state.week;
  $('cash').textContent = new Intl.NumberFormat('en-GB').format(state.cash);
  $('opponent').textContent = state.next ? state.next.opponent : 'No fixture scheduled';
  $('active-rules').textContent = rules === 'original' ? 'Original One-Nil 96 rules' : 'Expanded substitution rules';
  $('last-result').hidden = !result;
  if (result) $('score').textContent = `${result.club} ${result.score.join('–')} ${result.opponent}`;
}

async function request(path, options) {
  const response = await fetch(`/api/${path}`, options);
  const data = await response.json();
  if (!response.ok) throw new Error(data.error);
  return data;
}

async function submit(path, message, headers, body) {
  if (busy) return;
  busy = true;
  $('error').hidden = true;
  $('progress').textContent = message;
  $('progress').hidden = false;
  render();
  try {
    current = await request(path, {method: 'POST', headers: {'X-Onenil-Action': '1', ...headers}, body});
  } catch (error) {
    $('error').textContent = error.message;
    $('error').hidden = false;
    try { current = await request('state'); } catch { /* Keep the last confirmed state. */ }
  } finally {
    busy = false;
    $('progress').hidden = true;
    render();
  }
}

$('open-career').addEventListener('submit', event => {
  event.preventDefault();
  const files = ['save-file', 'league-file', 'exe-file'].map(id => $(id).files[0]);
  if (files.some(file => !file || file.size < 1 || file.size > 1024 * 1024)) {
    $('error').textContent = 'Select all three One-Nil 96 files, each under 1 MiB.';
    $('error').hidden = false;
    return;
  }
  const header = new DataView(new ArrayBuffer(12));
  files.forEach((file, i) => header.setUint32(i * 4, file.size));
  submit('load', 'Opening your career…', {'X-Onenil-Rules': $('rules').value},
    new Blob([header.buffer, ...files], {type: 'application/octet-stream'}));
});

$('play').addEventListener('click', () => {
  submit('play', 'Playing the week…', {'X-Onenil-Revision': current.revision});
});

$('exchange').addEventListener('submit', event => {
  event.preventDefault();
  const places = {from: Number($('move-from').value), to: Number($('move-to').value)};
  submit('swap', 'Exchanging players…',
    {'X-Onenil-Revision': current.revision, 'Content-Type': 'application/json'}, JSON.stringify(places));
});

request('state').then(data => { current = data; render(); }).catch(error => {
  $('error').textContent = error.message;
  $('error').hidden = false;
});
