// [derived: goal2 T393; designed: T312] Check both hosted files before opening the worker.
const originals = [
  ['ENGL-95.DAT', 66954, 'fc4bfa045b71ddede9692f40d6a4c0e3b29cc7334c1ec6e910c275f63f714352'],
  ['1-0.EXE', 106962, '89ff9c5f238f24e81a0c2440a46cdd8997280a65fc3cc3d97cb974f55280a80a'],
];

async function loadFile(base, [name, size, expected]) {
  const response = await fetch(new URL(name, base), {
    credentials: 'omit', redirect: 'error', referrerPolicy: 'no-referrer',
    signal: AbortSignal.timeout(15000),
  });
  if (!response.ok || !response.body) throw new Error(`Could not load ${name}.`);
  const reader = response.body.getReader();
  const data = new Uint8Array(size);
  let length = 0;
  try {
    for (;;) {
      const {done, value} = await reader.read();
      if (done) break;
      if (value.byteLength > size - length) throw new Error(`Invalid length for ${name}.`);
      data.set(value, length);
      length += value.byteLength;
    }
  } finally {
    await reader.cancel().catch(() => {});
  }
  if (length !== size) throw new Error(`Invalid length for ${name}.`);
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', data));
  const actual = Array.from(digest, byte => byte.toString(16).padStart(2, '0')).join('');
  if (actual !== expected) throw new Error(`Invalid digest for ${name}.`);
  return new Blob([data]);
}

export function fetchOriginals(base) {
  return Promise.all(originals.map(file => loadFile(base, file)));
}
