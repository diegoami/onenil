"""Loopback HTTP surface shared by the browser exhibition and career."""

import json
from http.server import BaseHTTPRequestHandler, HTTPServer


class LocalHandler(BaseHTTPRequestHandler):
    def reply(self, status, data, mime='application/json', *, download=None):
        payload = json.dumps(data).encode() if mime == 'application/json' else data
        self.send_response(status)
        self.send_header('Content-Type', mime)
        self.send_header('Content-Length', str(len(payload)))
        self.send_header('Cache-Control', 'no-store')
        self.send_header('X-Content-Type-Options', 'nosniff')
        if download is not None:
            self.send_header('Content-Disposition', f'attachment; filename="{download}"')
        self.end_headers()
        try:
            self.wfile.write(payload)
        except (BrokenPipeError, ConnectionResetError):
            # A navigator refresh can close the socket before a reply arrives.
            pass

    def local(self):
        return self.headers.get('Host') in (
            f'127.0.0.1:{self.server.server_port}', f'localhost:{self.server.server_port}')

    def log_message(self, *_):
        pass


def serve_local(port, handler, label):
    with HTTPServer(('127.0.0.1', port), handler) as server:
        print(f'{label}: http://127.0.0.1:{server.server_port}', flush=True)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass
