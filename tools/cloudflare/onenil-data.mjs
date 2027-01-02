// [derived: goal2 T399; designed: T312] Serve two owner-provided objects from R2.
const allowed = new Set(['/1-0.EXE', '/ENGL-95.DAT']);

export default {
  async fetch(request, env) {
    const {pathname} = new URL(request.url);
    const headers = {'Access-Control-Allow-Origin': env.SITE_ORIGIN};
    if (request.method !== 'GET' || !allowed.has(pathname)) {
      return new Response('Not found', {status: 404, headers});
    }
    const file = await env.DATA.get(pathname.slice(1));
    if (!file) return new Response('Not found', {status: 404, headers});
    return new Response(file.body, {headers: {
      ...headers, 'Content-Type': 'application/octet-stream',
      'Cache-Control': 'no-cache', 'ETag': file.httpEtag,
    }});
  },
};
