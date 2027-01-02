'use strict';

const $ = id => document.getElementById(id);
let current = {state: null};
let busy = false;
let renderedSave;
let autoplay = true;
let nextFrame;
let shownActions;
let renderedSetup;
let renderedMarket;
let renderedRecruitment;
let renderedJobs;

// [derived: T257] Display the native bit fields before submitting native menu edits.
const TACTICS = [
  ['Positioning', 'Hold position', 'Push forward'],
  ['Possession', 'Keep the ball', 'Pass quickly'],
  ['Passing', 'Short passes', 'Long passes'],
  ['Tackling', 'Avoid injury', 'Go in hard'],
  ['Pressing', 'Half pitch', 'Full pitch'],
  ['Defensive line', 'Drop back', 'Stand ground'],
  ['Offside', 'Play safe', 'Offside trap'],
  ['Marking', 'Zonal', 'Man to man'],
];
const SETTINGS = {2: 'Manager sackings', 4: 'Friendlies', 5: 'Automatic selection'};

function editButton(label, detail, edit, path = 'manage') {
  const button = document.createElement('button');
  button.type = 'button';
  button.className = 'download';
  button.textContent = detail ? `${label} · ${detail}` : label;
  button.addEventListener('click', async () => {
    await submit(path, '', {
      'X-Onenil-Revision': current.revision, 'Content-Type': 'application/json',
    }, JSON.stringify(edit));
    if (current.interaction) $('interaction').focus();
  });
  return button;
}

function renderPersonal() {
  const slot = Number($('tactical-player').value);
  const player = slot > 100 ? current.state?.reserves?.[slot - 101] : current.state?.squad?.[slot - 1];
  $('tactical-role').textContent = player?.position || '';
  if (!player) {
    $('personal-tactics').replaceChildren();
    return;
  }
  const instructions = TACTICS.slice(0, 4).map(([label, off, on], index) => {
    const own = player.instructions & (1 << (index + 4));
    const enabled = player.instructions & (1 << index);
    return editButton(label, own ? (enabled ? on : off) : 'Follow team', {
      kind: 'individual', slot, item: index + 1,
    });
  });
  const roles = [
    ['Earlier position', 'previous'], ['Later position', 'next'], ['Natural position', 'natural'],
  ].map(([label, direction]) => editButton(label, '', {kind: 'role', slot, direction}));
  const listing = editButton(player.listed ? 'Remove transfer listing' : 'List for transfer', '', {
    kind: 'listing', slot, listed: !player.listed,
  });
  const contracts = [
    ['Renew contract', 'renew'], ['Release from squad', 'release'],
  ].map(([label, operation]) => editButton(label, '', {slot, operation}, 'squad-action'));
  $('personal-tactics').replaceChildren(...roles, ...instructions, listing, ...contracts);
}

function renderMarketPlayers() {
  const key = $('market-kind').value === '1' ? 'domestic' : 'foreign';
  const players = current.scout_search || current.transfer_market?.[key] || [];
  $('market-player').replaceChildren(new Option(players.length ? 'Choose a player' : 'No matching players', ''), ...players.map(player =>
    new Option([player.name, player.club, player.position, player.age].filter(Boolean).join(' · '), player.id)));
}

function renderMarket(locked) {
  const market = current.scout_search || current.transfer_market;
  $('transfer-market').hidden = !market;
  if (market && market !== renderedMarket) {
    renderedMarket = market;
    $('market-kind').replaceChildren(...(current.scout_search ?
      [new Option('Scout results', 2)] : [new Option('Domestic', 1), new Option('Foreign', 0)]));
    renderMarketPlayers();
  }
  for (const id of ['market-kind', 'market-player', 'open-bid']) $(id).disabled = locked;
}

function renderDirectory(conditions, changed, locked) {
  $('scouting').hidden = !conditions;
  $('search-scout').disabled = locked;
  if (conditions && changed) {
    $('scout-conditions').replaceChildren(...conditions.map(([group, entries]) => {
      const panel = document.createElement('div');
      const title = document.createElement('h3');
      title.textContent = group;
      panel.append(title);
      const controls = document.createElement('div');
      controls.className = 'management-actions';
      for (const [item, label, active] of entries) {
        const button = editButton(label, '', {kind: 'scout', item});
        button.setAttribute('aria-pressed', String(active));
        controls.append(button);
      }
      panel.append(controls);
      return panel;
    }));
  }
  for (const button of $('scout-conditions').querySelectorAll('button')) button.disabled = locked;
  $('jobs').hidden = !current.jobs;
  if (current.jobs && current.jobs !== renderedJobs) {
    renderedJobs = current.jobs;
    $('job-club').replaceChildren(new Option('Choose a club', ''), ...current.jobs.map(club =>
      new Option(`${club.name} · ${club.division}`, club.id)));
  }
  $('job-club').disabled = $('apply-job').disabled = locked;
}

function staffSelection() {
  const role = Number($('staff-role').value);
  const members = current.recruitment?.staff[role - 1] || [];
  return members.find(member => String(member.id) === $('staff-member').value);
}

function renderStaffTerms() {
  const member = staffSelection();
  const money = new Intl.NumberFormat('en-GB');
  $('staff-confirm').textContent = member?.own ? 'Dismiss staff member' : 'Hire staff member';
  $('staff-confirm').disabled = busy || !member || !(member.own || member.available);
  $('staff-terms').textContent = !member ? '' : member.own ? 'Currently at your club' :
    member.available ? `Per match ${money.format(member.wage)} · Signing fee ${money.format(member.fee)}` :
    'Unavailable to join';
}

function renderStaffChoices() {
  const members = current.recruitment.staff[Number($('staff-role').value) - 1];
  $('staff-member').replaceChildren(new Option('Choose a staff member', ''), ...members.map(member =>
    new Option([member.name, member.club || 'Unattached'].join(' · '), member.id)));
  renderStaffTerms();
}

function renderRecruitment(locked) {
  const listing = current.recruitment;
  $('recruitment').hidden = !listing;
  if (!listing) return;
  if (listing !== renderedRecruitment) {
    renderedRecruitment = listing;
    renderStaffChoices();
    $('trial-position').replaceChildren(...listing.youth_roles.map(([code, name]) => new Option(name, code)));
  }
  for (const id of ['staff-role', 'staff-member', 'trial-position', 'trial-length', 'trial-confirm']) {
    $(id).disabled = locked;
  }
  renderStaffTerms();
}

function renderManagement(state, changed, locked) {
  $('management').hidden = !state?.management;
  if (!state?.management) return;
  if (changed) {
    const {team, settings} = state.management;
    $('club-tactics').hidden = team === null;
    $('player-tactics').hidden = !state.squad;
    $('team-tactics').replaceChildren(...TACTICS.map(([label, off, on], index) =>
      editButton(label, team & (1 << index) ? on : off, {kind: 'team', item: index + 1})));
    $('career-settings').replaceChildren(...settings.map(([item, enabled]) =>
      editButton(SETTINGS[item], enabled ? 'On' : 'Off', {kind: 'setting', item})));
    const select = $('tactical-player');
    const selected = select.value;
    const players = [
      ...(state.squad || []).map((player, index) => [player, index + 1]),
      ...(state.reserves || []).map((player, index) => [player, index + 101]),
    ];
    select.replaceChildren(new Option('Choose a player', ''), ...players.flatMap(([player, slot]) =>
      player ? [new Option(player.name, slot)] : []));
    if ([...select.options].some(option => option.value === selected)) select.value = selected;
    renderPersonal();
  }
  for (const control of $('management').querySelectorAll('button, select')) control.disabled = locked;
}

function drawPitch(figures) {
  const pitch = $('pitch');
  const context = pitch.getContext('2d');
  const {width, height} = pitch;
  context.fillStyle = '#164633';
  context.fillRect(0, 0, width, height);
  context.strokeStyle = '#87ab92';
  context.lineWidth = 2;
  context.strokeRect(48, 37, width - 96, height - 74);
  context.strokeRect(48, 107, 111, height - 214);
  context.strokeRect(width - 159, 107, 111, height - 214);
  context.beginPath();
  context.moveTo(width / 2, 37);
  context.lineTo(width / 2, height - 37);
  context.moveTo(width / 2 + 46, height / 2);
  context.arc(width / 2, height / 2, 46, 0, 2 * Math.PI);
  context.stroke();
  context.font = 'bold 14px system-ui, sans-serif';
  context.textAlign = 'center';
  context.textBaseline = 'middle';
  for (const [column, row, label, side] of figures) {
    const x = width / 2 + column * 10;
    const y = height / 2 + row * 17;
    context.fillStyle = side === 'listed' ? '#e6c981' : side === 'opponent' ? '#b9d1f6' : '#f7fff1';
    context.beginPath();
    context.arc(x, y, side === 'ball' ? 4 : side === 'official' ? 3 : 10, 0, 2 * Math.PI);
    context.fill();
    if (side === 'listed' || side === 'opponent') {
      context.fillStyle = '#17251d';
      context.fillText(label, x, y);
    }
  }
}

function renderInteraction(prompt) {
  clearTimeout(nextFrame);
  $('interaction').hidden = !prompt;
  if (!prompt) return;
  const live = prompt.kind === 'play';
  const board = prompt.match;
  if ($('interaction-heading').textContent !== prompt.title) $('interaction-heading').textContent = prompt.title;
  $('match-view').hidden = !board;
  $('match-clock').textContent = board && prompt.kind !== 'result' ? `${board.remaining} min left` : '';
  if (board) {
    [$('live-team-first').textContent, $('live-team-second').textContent] = board.teams;
    $('live-score').textContent = board.score.join('–');
    drawPitch(board.figures || []);
    $('commentary').replaceChildren(...(board.commentary || []).map(line => {
      const item = document.createElement('li');
      item.textContent = line;
      return item;
    }));
  }
  $('interaction-rows').replaceChildren(...prompt.rows.map(([text, selected]) => {
    const row = document.createElement('p');
    row.textContent = text;
    row.classList.toggle('selected', selected);
    return row;
  }));
  const signature = JSON.stringify([prompt.actions, live && autoplay]);
  if (signature !== shownActions) {
    shownActions = signature;
    $('interaction-actions').replaceChildren(...prompt.actions.filter(() => !live || !autoplay).map(([choice, label]) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.dataset.choice = choice;
      button.textContent = live ? 'Next frame' : label;
      return button;
    }));
  }
  for (const button of $('interaction-actions').children) button.disabled = busy;
  $('pause-match').hidden = !live;
  $('pause-match').textContent = autoplay ? 'Pause playback' : 'Resume playback';
  $('cancel-week').disabled = busy;
  $('cancel-week').textContent = prompt.cancel_label || 'Cancel week';
  if (live && autoplay && !busy) nextFrame = setTimeout(() => respond('continue'), 95);
}

function renderSquad(state, changed) {
  const squad = state?.squad;
  $('squad').hidden = !squad;
  $('squad-link').hidden = !squad;
  for (const id of ['move-from', 'move-to', 'swap']) $(id).disabled = busy || !!current.interaction || !!current.setup;
  if (!squad || !changed) return;
  const from = $('move-from');
  const to = $('move-to');
  from.replaceChildren(new Option('Choose a player', ''));
  to.replaceChildren(new Option('Choose a place', ''));
  const placeRow = (player, slot, place) => {
    const row = document.createElement('tr');
    const label = `${place} · ${player?.name || 'Empty'}`;
    if (player) from.add(new Option(label, slot));
    to.add(new Option(label, slot));
    const availability = player ? (player.available ? 'Available' : 'Unavailable') : '—';
    const status = player?.trial ? `On trial · ${availability}` : availability;
    for (const value of [place, player?.name || 'Empty', player?.position || '—', status]) {
      row.insertCell().textContent = value;
    }
    return row;
  };
  const rows = squad.map((player, index) =>
    placeRow(player, index + 1, `${index < 11 ? 'Starter' : 'Reserve'} ${index + 1}`));
  const reserveRows = (state.reserves || []).flatMap((player, index) => {
    const row = placeRow(player, index + 101, `Pool ${index + 1}`);
    return player ? [row] : [];
  });
  $('squad-rows').replaceChildren(...rows);
  $('reserve-rows').replaceChildren(...reserveRows);
  $('reserve-pool').hidden = !reserveRows.length;
}

function standingRows(table) {
  return (table?.rows || []).map(entry => {
    const row = document.createElement('tr');
    row.classList.toggle('managed', entry.managed);
    row.insertCell().textContent = entry.position;
    const name = document.createElement('th');
    name.scope = 'row';
    name.textContent = entry.club;
    row.append(name);
    for (const value of [entry.played, ...entry.totals, entry.scored, entry.conceded,
      entry.scored - entry.conceded, entry.points]) {
      row.insertCell().textContent = value;
    }
    return row;
  });
}

function renderStandings(overview) {
  const table = overview.tables.find(table => String(table.division) === $('division').value);
  $('standings-body').replaceChildren(...standingRows(table));
}

function renderOverview(overview) {
  $('season-overview').hidden = !(overview?.calendar.length || overview?.tables.length);
  $('overview-link').hidden = $('season-overview').hidden;
  if (!overview) return;
  $('league-tables').hidden = !overview.tables.length;
  $('calendar').hidden = !overview.calendar.length;
  const select = $('division');
  const displayed = select.value || String(overview.division);
  select.replaceChildren(...overview.tables.map(table => new Option(table.name, table.division)));
  if (overview.tables.some(table => String(table.division) === displayed)) select.value = displayed;
  renderStandings(overview);
  $('calendar-body').replaceChildren(...fixtureRows(overview.calendar));
}

function resultCell(row, game) {
  const result = row.insertCell();
  const score = document.createElement('span');
  score.dataset.score = '';
  score.textContent = game.score?.join('–') || 'Scheduled';
  result.append(score);
  if (game.advanced !== null) {
    const decider = document.createElement('small');
    decider.textContent = game.advanced ? 'Advanced' : 'Opponent advanced';
    result.append(decider);
  }
}

function dataRow(values) {
  const row = document.createElement('tr');
  for (const value of values) row.insertCell().textContent = value ?? '—';
  return row;
}

function fixtureRows(calendar) {
  return calendar.map(game => {
    const row = dataRow([game.week, game.opponent, game.competition, game.venue]);
    row.dataset.week = game.week;
    resultCell(row, game);
    return row;
  });
}

const archiveViews = ['tables', 'cups', 'calendar', 'scorers', 'record', 'squad'];
const cupNames = [[3, 'League Cup'], [4, 'FA Cup'], [6, 'European Cup'],
  [7, 'Cup Winners’ Cup'], [8, 'UEFA Cup']];
let renderedHistory = null;

function cupRows(clubs, kind) {
  const byId = new Map(clubs.map(club => [club.id, club]));
  const games = clubs.flatMap(club => club.calendar.filter(game => {
    if (game.kind !== kind || !game.score) return false;
    const mirrored = byId.get(game.opponent_id)?.calendar.some(other =>
      other.week === game.week && other.kind === kind && other.opponent_id === club.id && other.score);
    return !mirrored || game.venue === 'Home' || (game.venue === 'Neutral' && club.id < game.opponent_id);
  }).map(game => ({game, club: club.name})));
  games.sort((a, b) => a.game.week - b.game.week || a.club.localeCompare(b.club));
  return games.map(({game, club}) => {
    const row = dataRow([game.week, club, game.opponent, game.competition]);
    resultCell(row, game);
    return row;
  });
}

function renderHistoryView() {
  const history = current.history;
  const view = $('archive-view').value;
  const division = Number($('archive-division').value);
  const club = history.clubs.find(club => String(club.id) === $('archive-club').value);
  const tables = history.tables;
  for (const tab of archiveViews) $(`archive-${tab}`).hidden = tab !== view;
  $('archive-division').hidden = $('archive-division-label').hidden = !['tables', 'scorers'].includes(view);
  $('archive-club').hidden = $('archive-club-label').hidden = !['calendar', 'record', 'squad'].includes(view);
  $('archive-cup').hidden = $('archive-cup-label').hidden = view !== 'cups';
  let rows;
  if (view === 'tables') {
    rows = standingRows(tables.find(table => table.division === division));
  } else if (view === 'cups') {
    rows = cupRows(history.clubs, Number($('archive-cup').value));
  } else if (view === 'calendar') {
    rows = fixtureRows(club.calendar);
  } else if (view === 'scorers') {
    rows = (history.scorers[division - 1] || []).map(dataRow);
  } else if (view === 'squad') {
    rows = club.squad.map(dataRow);
  } else {
    const record = club.record;
    rows = [
      ...record.titles.map((titles, i) => [`${tables[i]?.name || 'Division ' + (i + 1)} titles`, titles]),
      ['Domestic cups won', record.domestic_cups[0]], ['Domestic cup runners-up', record.domestic_cups[1]],
      ['European cups won', record.european_cups[0]], ['European cup runners-up', record.european_cups[1]],
      ['Most league points', record.points], ['Most league goals', record.goals],
      ['Longest winning run', record.form[0]], ['Longest losing run', record.form[1]],
      ['Longest run without a win', record.form[2]], ['Longest unbeaten run', record.form[3]],
    ];
    for (const [label, result] of [['Record win', record.record_win], ['Record defeat', record.record_defeat]]) {
      if (result) rows.push([label, `${result[1]}–${result[2]} vs ${result[0]}`]);
    }
    rows = rows.map(dataRow);
  }
  $(`archive-${view}`).tBodies[0].replaceChildren(...rows);
  $('archive-empty').hidden = !!rows.length;
}

function renderHistory(history) {
  $('career-layout').hidden = !!history;
  $('past-season').hidden = !history;
  $('close-history').disabled = busy;
  if (!history || history === renderedHistory) return;
  renderedHistory = history;
  $('history-heading').textContent = `Season ${history.season.join('–')}`;
  $('archive-view').value = 'tables';
  $('archive-division').replaceChildren(...history.tables.map(table => new Option(table.name, table.division)));
  const managedTable = history.tables.find(table => table.rows.some(row => row.managed));
  if (managedTable) $('archive-division').value = managedTable.division;
  const clubs = [...history.clubs].sort((a, b) => a.name.localeCompare(b.name));
  $('archive-club').replaceChildren(...clubs.map(club => new Option(club.name, club.id)));
  if (history.clubs.some(club => club.id === history.managed)) $('archive-club').value = history.managed;
  $('archive-cup').replaceChildren(...cupNames.map(([id, label]) => new Option(label, id)));
  renderHistoryView();
}

function updateManagerDefault() {
  const club = current.setup.clubs.find(club => String(club.id) === $('setup-club').value);
  $('setup-manager').placeholder = club?.manager || '';
}

function renderSetup() {
  const {setup, setup_revision: revision} = current;
  $('setup').hidden = !setup;
  $('create').disabled = $('discard-setup').disabled = busy;
  if (!setup || renderedSetup === revision) return;
  renderedSetup = revision;
  $('setup-season').textContent = setup.season.join('–');
  const divisions = new Map();
  for (const club of setup.clubs) {
    if (!divisions.has(club.division)) {
      const group = document.createElement('optgroup');
      group.label = club.division;
      divisions.set(club.division, group);
    }
    divisions.get(club.division).append(new Option(club.name, club.id));
  }
  $('setup-club').replaceChildren(new Option('Choose a club', ''), ...divisions.values());
  $('setup-country').replaceChildren(new Option('League default', 0),
    ...setup.nationalities.map(([code, name]) => new Option(name, code)));
  $('setup-manager').value = '';
  updateManagerDefault();
}

function render() {
  const {state, result, rules, interaction} = current;
  $('hosted-session').hidden = !current.hosted;
  $('end-session').hidden = !(state || current.history || current.setup);
  $('end-session').disabled = busy;
  const locked = busy || !!interaction || !!current.setup;
  $('open').disabled = $('new-career').disabled = locked;
  $('play').disabled = locked;
  $('watch').disabled = locked || !state?.next;
  $('browse-market').disabled = locked || !state?.club;
  $('browse-recruitment').disabled = locked || !state?.club;
  $('browse-jobs').disabled = locked || !state;
  $('week-decisions').disabled = busy || !!interaction;
  $('archive').hidden = $('view-saved-archive').hidden = !current.season_archive;
  $('browser-storage').hidden = !staticCareer;
  if (browserCareer) {
    $('save-download').href = browserCareer.saveUrl;
    $('save-download').download = 'One-Nil-career.1-0';
    $('archive').href = browserCareer.archiveUrl;
    $('archive').download = current.season_archive || '';
  }
  $('view-archive').disabled = $('view-saved-archive').disabled = locked;
  renderHistory(current.history);
  $('career').hidden = !state;
  renderSetup();
  renderInteraction(interaction);
  const changed = renderedSave !== current.save_revision;
  if (changed) {
    renderedSave = current.save_revision;
    renderOverview(state?.overview);
  }
  renderSquad(state, changed);
  renderManagement(state, changed, locked);
  renderMarket(locked);
  renderRecruitment(locked);
  renderDirectory(state?.scout_conditions, changed, locked);
  if (!state) {
    $('club').textContent = 'No career open';
    return;
  }
  $('club').textContent = state.club || 'Between clubs';
  $('manager-name').textContent = state.manager;
  $('season').textContent = state.season.join('–');
  $('week-number').textContent = state.week;
  $('cash').textContent = new Intl.NumberFormat('en-GB').format(state.cash);
  $('opponent').textContent = state.next ? state.next.opponent : 'No fixture scheduled';
  $('active-rules').textContent = rules === 'original' ? 'Original One-Nil 96 rules' : 'Expanded substitution rules';
  $('last-result').hidden = !result;
  if (result) $('score').textContent = `${result.club} ${result.score.join('–')} ${result.opponent}`;
}

const staticCareer = document.documentElement.hasAttribute('data-static-career');
const originalsBase = staticCareer ? document.documentElement.dataset.originalsBase : '';
let browserCareer;
let hostedOriginals;

if (originalsBase) {
  $('original-files').open = false;
  $('league-file').required = $('exe-file').required = false;
}

async function request(path, options) {
  if (staticCareer) {
    if (!browserCareer) {
      const {BrowserCareer} = await import('./browser-career.js');
      browserCareer = new BrowserCareer();
    }
    return browserCareer.request(path, options);
  }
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
  $('progress').hidden = !message;
  render();
  try {
    const packet = typeof body === 'function' ? await body() : body;
    current = await request(path, {method: 'POST', headers: {'X-Onenil-Action': '1', ...headers}, body: packet});
  } catch (error) {
    autoplay = false;
    $('error').textContent = error.message;
    $('error').hidden = false;
    try { current = await request('state'); } catch { /* Keep the last confirmed state. */ }
  } finally {
    busy = false;
    $('progress').hidden = true;
    render();
  }
}

function respond(choice) {
  return submit('respond', '', {
    'X-Onenil-Revision': current.revision, 'Content-Type': 'application/json',
  }, JSON.stringify(choice));
}

async function careerPacket(save) {
  let league = $('league-file').files[0];
  let exe = $('exe-file').files[0];
  if (originalsBase && !league && !exe) {
    try {
      hostedOriginals ||= import('./hosted-originals.js').then(module => module.fetchOriginals(originalsBase));
      [league, exe] = await hostedOriginals;
    } catch {
      hostedOriginals = undefined;
      $('original-files').open = true;
      throw new Error('The hosted game files could not be verified. Try again or choose your league DAT and 1-0.EXE.');
    }
  }
  const files = [save, league, exe];
  const required = save ? files : [league, exe];
  if (required.some(file => !file || file.size < 1 || file.size > 1024 * 1024)) {
    $('original-files').open = true;
    throw new Error('Choose a matching league DAT and 1-0.EXE. Each file must be under 1 MiB.');
  }
  const header = new DataView(new ArrayBuffer(12));
  files.forEach((file, i) => header.setUint32(i * 4, file?.size || 0));
  return new Blob([header.buffer, ...required], {type: 'application/octet-stream'});
}

$('open-career').addEventListener('submit', event => {
  event.preventDefault();
  const fresh = event.submitter?.id === 'new-career';
  const history = event.submitter?.id === 'view-archive';
  const save = fresh ? null : $(history ? 'season-file' : 'save-file').files[0];
  if (!fresh && (!save || save.size < 1 || save.size > 1024 * 1024)) {
    $('error').textContent = history ? 'Choose a past-season file under 1 MiB.' : 'Choose a saved game under 1 MiB.';
    $('error').hidden = false;
    return;
  }
  const packet = () => careerPacket(save);
  if (history) return openArchive(packet, 'view-archive');
  const useHosted = originalsBase && !$('league-file').files.length && !$('exe-file').files.length;
  const progress = useHosted && !hostedOriginals ? 'Loading the game files…' :
    fresh ? 'Loading clubs…' : 'Opening your career…';
  submit(fresh ? 'new' : 'load', progress, {'X-Onenil-Rules': $('rules').value}, packet);
});

async function openArchive(packet, source) {
  await submit('view-archive', 'Opening past season…', {}, packet);
  if (!current.history) return;
  archiveSource = source;
  $('past-season').focus();
}

let archiveSource = 'view-archive';
$('view-saved-archive').addEventListener('click', () => openArchive(undefined, 'view-saved-archive'));
$('close-history').addEventListener('click', async () => {
  await submit('close-history', '', {});
  if (!current.history) $(archiveSource).focus();
});
for (const part of ['view', 'division', 'club', 'cup']) {
  $(`archive-${part}`).addEventListener('change', renderHistoryView);
}

$('end-session').addEventListener('click', () => {
  if (window.confirm('End this session and delete its working files? Download your save first.')) {
    submit('end-session', '', {});
  }
});

$('setup-club').addEventListener('change', updateManagerDefault);
$('create-career').addEventListener('submit', event => {
  event.preventDefault();
  const fields = {
    club: Number($('setup-club').value), manager: $('setup-manager').value,
    nationality: Number($('setup-country').value),
  };
  submit('create', 'Creating your career…', {
    'X-Onenil-Revision': current.setup_revision, 'Content-Type': 'application/json',
  }, JSON.stringify(fields));
});
$('discard-setup').addEventListener('click', () => {
  submit('discard-setup', '', {'X-Onenil-Revision': current.setup_revision});
});

$('play').addEventListener('click', () => {
  startWeek('play', 'Playing the week…');
});

async function startWeek(mode, message) {
  autoplay = true;
  await submit(mode, message, {
    'X-Onenil-Revision': current.revision,
    'X-Onenil-Decisions': $('week-decisions').checked ? 'manual' : 'preset',
  });
  if (current.interaction) $('interaction').focus();
}

$('watch').addEventListener('click', () => {
  startWeek('watch', 'Starting the match…');
});
$('interaction-actions').addEventListener('click', event => {
  const choice = event.target.dataset.choice;
  if (choice) respond(choice);
});
$('pause-match').addEventListener('click', () => {
  autoplay = !autoplay;
  renderInteraction(current.interaction);
});
$('cancel-week').addEventListener('click', () => respond('cancel'));
$('interaction').addEventListener('keydown', event => {
  const choice = {
    ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right',
    Enter: 'enter', Escape: 'escape', Insert: 'insert', ' ': 'space', c: 'computer', y: 'yes', n: 'no',
  }[event.key];
  if (event.target instanceof HTMLButtonElement && ['Enter', ' '].includes(event.key)) return;
  if (current.interaction?.actions.some(([action]) => action === choice)) {
    event.preventDefault();
    if (!event.repeat) respond(choice);
  }
});

$('exchange').addEventListener('submit', event => {
  event.preventDefault();
  const places = {from: Number($('move-from').value), to: Number($('move-to').value)};
  submit('swap', 'Exchanging players…',
    {'X-Onenil-Revision': current.revision, 'Content-Type': 'application/json'}, JSON.stringify(places));
});

$('division').addEventListener('change', () => renderStandings(current.state.overview));
$('tactical-player').addEventListener('change', renderPersonal);
$('market-kind').addEventListener('change', renderMarketPlayers);
$('browse-market').addEventListener('click', async () => {
  await submit('market', 'Opening the transfer market…', {'X-Onenil-Revision': current.revision});
  if (current.transfer_market) $('market-kind').focus();
});
$('bid-form').addEventListener('submit', async event => {
  event.preventDefault();
  const bid = {kind: Number($('market-kind').value), player: Number($('market-player').value)};
  await submit('bid', 'Opening the bid…', {
    'X-Onenil-Revision': current.revision, 'Content-Type': 'application/json',
  }, JSON.stringify(bid));
  if (current.interaction) $('interaction').focus();
});

$('browse-recruitment').addEventListener('click', async () => {
  await submit('recruitment', 'Opening staff and youth…', {'X-Onenil-Revision': current.revision});
  if (current.recruitment) $('staff-role').focus();
});
$('staff-role').addEventListener('change', renderStaffChoices);
$('staff-member').addEventListener('change', renderStaffTerms);
$('staff-form').addEventListener('submit', event => {
  event.preventDefault();
  const member = staffSelection();
  if (!member) return;
  const edit = {kind: 'staff', role: Number($('staff-role').value), id: member.id, hire: !member.own};
  submit('manage', '', {
    'X-Onenil-Revision': current.revision, 'Content-Type': 'application/json',
  }, JSON.stringify(edit));
});
$('youth-form').addEventListener('submit', event => {
  event.preventDefault();
  const edit = {kind: 'trial', line: Number($('trial-position').value), period: Number($('trial-length').value)};
  submit('manage', '', {
    'X-Onenil-Revision': current.revision, 'Content-Type': 'application/json',
  }, JSON.stringify(edit));
});

$('search-scout').addEventListener('click', async () => {
  await submit('scout-search', 'Searching for players…', {'X-Onenil-Revision': current.revision});
  if (current.scout_search) $('market-player').focus();
});
$('browse-jobs').addEventListener('click', async () => {
  await submit('jobs', 'Opening the club directory…', {'X-Onenil-Revision': current.revision});
  if (current.jobs) $('job-club').focus();
});
$('job-form').addEventListener('submit', async event => {
  event.preventDefault();
  await submit('apply-job', '', {
    'X-Onenil-Revision': current.revision, 'Content-Type': 'application/json',
  }, JSON.stringify(Number($('job-club').value)));
  if (current.interaction) $('interaction').focus();
});

request('state').then(data => { current = data; render(); }).catch(error => {
  $('error').textContent = error.message;
  $('error').hidden = false;
});
