// [designed: T311] The same native command loop pauses inside this worker
// when it asks for a match key or weekly decision.
let engine;
let queuedCommand;
let commit;

async function start({files, rules, mode, minutes}) {
  if (typeof WebAssembly.Suspending !== 'function' || typeof WebAssembly.promising !== 'function') {
    throw new Error('This game needs a browser with WebAssembly JavaScript Promise Integration.');
  }
  const memory = () => engine.exports.memory.buffer;
  const imports = {career: {
    receive_command: new WebAssembly.Suspending(async (pointer, capacity) => {
      const command = await new Promise(resolve => { queuedCommand = resolve; });
      const bytes = new TextEncoder().encode(JSON.stringify(command));
      if (bytes.length > capacity) throw new Error('The career command is too large.');
      new Uint8Array(memory(), pointer, bytes.length).set(bytes);
      return bytes.length;
    }),
    send_reply(pointer, size) {
      const data = new TextDecoder().decode(new Uint8Array(memory(), pointer, size));
      const save = commit;
      commit = undefined;
      postMessage({reply: JSON.parse(data), save}, save ? [save.buffer] : []);
    },
    save_committed(pointer, size) {
      commit = new Uint8Array(memory(), pointer, size).slice();
    },
  }};
  const response = await fetch(new URL('./career.wasm', import.meta.url));
  if (!response.ok) throw new Error('The career engine could not be downloaded.');
  const {instance} = await WebAssembly.instantiateStreaming(response, imports);
  engine = instance;
  const size = files.reduce((total, file) => total + file.length, 0);
  const pointer = engine.exports.career_input(size);
  if (!pointer) throw new Error('The career files are too large.');
  const target = new Uint8Array(memory(), pointer, size);
  let offset = 0;
  for (const file of files) {
    target.set(file, offset);
    offset += file.length;
  }
  await WebAssembly.promising(engine.exports.career_start)(
    files[0].length, files[1].length, rules === 'expanded', mode, minutes, minutes);
}

self.onmessage = ({data}) => {
  if (data.command) {
    const resume = queuedCommand;
    queuedCommand = undefined;
    if (resume) resume(data.command);
    else postMessage({error: 'The browser career is busy.'});
  } else {
    start(data).catch(error => postMessage({error: error.message}));
  }
};
