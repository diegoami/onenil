'use strict';

const $ = id => document.getElementById(id);
let current = {state: null};
let busy = false;

function render() {
  const {state, result, rules} = current;
  $('open').disabled = busy;
  $('play').disabled = busy;
  $('career').hidden = !state;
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

request('state').then(data => { current = data; render(); }).catch(error => {
  $('error').textContent = error.message;
  $('error').hidden = false;
});
