// A provider that needs no network: a local server speaking the same
// contract, answering with whatever `reply(body)` returns. The runner's own
// tests use it, and `--fake` uses it to show a run without a model.
import { createServer } from 'node:http';

/** Starts the server on a free local port. `reply(body)` returns the text of
 * the answer, or `{status}` to answer with an error. Resolves to
 * `{apiBase, calls, close}`; `calls` holds every request body received. */
export function fake(reply) {
  const calls = [];
  const server = createServer((req, res) => {
    let raw = '';
    req.on('data', (chunk) => (raw += chunk));
    req.on('end', () => {
      if (req.method !== 'POST' || !req.url.endsWith('/chat/completions')) {
        res.writeHead(404).end();
        return;
      }
      const body = JSON.parse(raw);
      calls.push({ body, authorization: req.headers.authorization ?? null });
      const out = reply(body);
      if (out && typeof out === 'object') {
        res.writeHead(out.status ?? 500, { 'content-type': 'application/json' });
        res.end(JSON.stringify({ error: { message: 'refused' } }));
        return;
      }
      res.writeHead(200, { 'content-type': 'application/json' });
      res.end(
        JSON.stringify({
          model: body.model,
          choices: [{ index: 0, message: { role: 'assistant', content: out } }],
          usage: { prompt_tokens: 0, completion_tokens: 0 },
        }),
      );
    });
  });
  return new Promise((resolve) => {
    server.listen(0, '127.0.0.1', () => {
      resolve({
        apiBase: `http://127.0.0.1:${server.address().port}/v1`,
        calls,
        close: () => new Promise((done) => server.close(done)),
      });
    });
  });
}

/** A reply function that answers each case with its own `sample`, found by
 * the case's messages without the system one (a run may replace that).
 * Anything else gets an empty answer. */
export function samples(cases) {
  const key = (messages) => JSON.stringify(messages.filter((m) => m.role !== 'system'));
  const byQuestion = new Map(cases.map((c) => [key(c.messages), c.sample]));
  return (body) => byQuestion.get(key(body.messages)) ?? '';
}
