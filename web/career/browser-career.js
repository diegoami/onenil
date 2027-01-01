// [designed: T311] Keep one career in browser memory and commit each save
// together with its new dashboard. Uploaded files never leave the browser.
const MAX_FILE = 1024 * 1024;
const catalogue = {'market': 'transfer_market', 'recruitment': 'recruitment',
  'scout-search': 'scout_search', 'jobs': 'jobs'};
const uploads = {'load': 0, 'new': 1, 'view-archive': 2};

class CareerWorker {
  constructor(files, rules) {
    this.files = files;
    this.rules = rules;
    this.save = files[0];
    this.worker = new Worker(new URL('./wasm-worker.js', import.meta.url), {type: 'module'});
    this.worker.onmessage = ({data}) => {
      if (data.save) this.save = data.save;
      this.accept(data);
    };
    this.worker.onerror = error => this.accept({error: error.message});
  }

  accept({reply, error}) {
    if (error) this.fault = error;
    const handler = this.pending;
    this.pending = null;
    if (!handler) return;
    if (error || reply.error) handler.reject(new Error(error || reply.error));
    else handler.resolve(reply);
  }

  send(message) {
    if (this.fault) return Promise.reject(new Error(this.fault));
    if (this.pending) return Promise.reject(new Error('The browser career is busy.'));
    return new Promise((resolve, reject) => {
      this.pending = {resolve, reject};
      this.worker.postMessage(message);
    });
  }

  open(mode) {
    const now = new Date();
    return this.send({files: this.files, rules: this.rules, mode,
      minutes: now.getHours() * 60 + now.getMinutes()});
  }

  command(command) { return this.send({command}); }
  close() { this.worker.terminate(); }
}

async function unpack(packet, fresh) {
  const blob = await packet.arrayBuffer();
  const header = new DataView(blob);
  if (blob.byteLength < 12) throw new Error('Choose a save, its league file and your 1-0.EXE.');
  const sizes = [0, 4, 8].map(at => header.getUint32(at));
  if (fresh !== (sizes[0] === 0) || sizes.some(size => size > MAX_FILE)
      || !sizes[1] || !sizes[2] || sizes.reduce((a, b) => a + b, 12) !== blob.byteLength) {
    throw new Error('The career files are incomplete or too large.');
  }
  let offset = 12;
  return sizes.map(size => {
    const file = new Uint8Array(blob, offset, size);
    offset += size;
    return file;
  });
}

export class BrowserCareer {
  constructor() {
    this.worker = this.setup = null;
    this.revision = this.saveRevision = this.setupRevision = null;
    this.snapshot = {state: null};
    this.archive = this.history = this.interaction = null;
    this.saveUrl = this.archiveUrl = '';
  }

  state(extra) {
    return {...this.snapshot, ...extra, revision: this.revision, save_revision: this.saveRevision,
      rules: this.worker?.rules, interaction: this.interaction, history: this.history,
      setup: this.setup?.snapshot.setup, setup_revision: this.setupRevision,
      season_archive: this.archive?.name};
  }

  install(worker, state) {
    this.worker?.close();
    this.worker = worker;
    this.archive = this.history = null;
    URL.revokeObjectURL(this.archiveUrl);
    this.archiveUrl = '';
    this.save(state);
    return this.state();
  }

  save(snapshot) {
    const {archive, ...state} = snapshot;
    this.snapshot = state;
    this.interaction = null;
    this.revision = this.saveRevision = crypto.randomUUID();
    URL.revokeObjectURL(this.saveUrl);
    this.saveUrl = URL.createObjectURL(new Blob([this.worker.save]));
    if (archive) {
      this.archive = {name: archive.name, bytes: Uint8Array.from(archive.bytes)};
      URL.revokeObjectURL(this.archiveUrl);
      this.archiveUrl = URL.createObjectURL(new Blob([this.archive.bytes]));
    }
  }

  cancelSetup() {
    this.setup?.worker.close();
    this.setup = this.setupRevision = null;
  }

  async load(path, packet, rules) {
    if (this.interaction || this.history) {
      throw new Error('Close the current decision or past season before opening a career.');
    }
    const files = await unpack(packet, path === 'new');
    const worker = new CareerWorker(files, rules);
    try {
      const snapshot = await worker.open(uploads[path]);
      this.cancelSetup();
      if (path === 'new') {
        this.setup = {worker, snapshot};
        this.setupRevision = crypto.randomUUID();
        return this.state();
      }
      return this.install(worker, snapshot);
    } catch (error) {
      worker.close();
      throw error;
    }
  }

  async viewArchive(packet) {
    if (this.setup || this.interaction) {
      throw new Error('Close the current setup or decision before viewing a season.');
    }
    if (!packet && !this.archive) throw new Error('Choose a season archive and its original files.');
    const files = packet ? await unpack(packet, false) : [this.archive.bytes, ...this.worker.files.slice(1)];
    const reader = new CareerWorker(files, 'original');
    try {
      this.history = (await reader.open(2)).history;
      return this.state();
    } finally {
      reader.close();
    }
  }

  async request(path, {body, headers} = {}) {
    if (path === 'state') return this.state();
    const revision = headers?.['X-Onenil-Revision'];
    if (path === 'load' || path === 'new') return this.load(path, body, headers['X-Onenil-Rules']);
    if (path === 'view-archive') return this.viewArchive(body);
    if (path === 'close-history') {
      this.history = null;
      return this.state();
    }
    if (path === 'create' || path === 'discard-setup') {
      if (!this.setup || revision !== this.setupRevision) throw new Error('Choose from the current club list.');
      if (path === 'discard-setup') {
        this.cancelSetup();
        return this.state();
      }
      const {worker} = this.setup;
      const snapshot = await worker.command({action: 'create', ...JSON.parse(body)});
      this.setup = this.setupRevision = null;
      return this.install(worker, snapshot);
    }

    if (!this.worker || this.setup || this.history || this.revision !== revision
        || Boolean(this.interaction) !== (path === 'respond')) {
      throw new Error('Use the actions on the current career screen.');
    }
    const action = path.replaceAll('-', '_');
    let command = {action};
    if (path === 'play' || path === 'watch') command.decisions = headers['X-Onenil-Decisions'] === 'manual';
    if (path === 'manage') command.edit = JSON.parse(body);
    if (path === 'respond') command.choice = JSON.parse(body);
    if (path === 'apply-job') command.club = JSON.parse(body);
    if (['squad-action', 'swap', 'bid'].includes(path)) command = {...command, ...JSON.parse(body)};

    let next;
    try {
      next = await this.worker.command(command);
    } catch (error) {
      if (this.worker.fault) {
        this.interaction = null;
        this.revision = crypto.randomUUID();
      }
      throw error;
    }
    if (Object.hasOwn(catalogue, path)) return this.state({[catalogue[path]]: next[action]});
    if (next.interaction || next.cancelled || next.failed) {
      if (this.interaction || next.interaction) this.revision = crypto.randomUUID();
      this.interaction = next.interaction || null;
      if (next.failed) throw new Error(next.failed);
    } else {
      this.save(next);
    }
    return this.state();
  }
}
