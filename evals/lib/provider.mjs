// One chat completion through the OpenAI-compatible contract the site uses
// (`crates/providers/openai_compat`): POST {api_base}/chat/completions with a
// bearer key, the reply in choices[0].message.content.

/** `{reply}` or `{error}`. The error names the kind only: a status, a
 * timeout, an empty reply. Never the key and never the provider's own text. */
export async function complete({ apiBase, apiKey, model, messages, temperature = 0, maxTokens, timeoutMs = 60000 }) {
  const body = { model, messages, temperature };
  if (maxTokens) body.max_tokens = maxTokens;
  const headers = { 'content-type': 'application/json' };
  if (apiKey) headers.authorization = `Bearer ${apiKey}`;
  let url;
  try {
    url = new URL(`${apiBase.replace(/\/+$/, '')}/chat/completions`);
  } catch {
    return { error: 'api base is not a URL' };
  }
  let res;
  try {
    res = await fetch(url, {
      method: 'POST',
      headers,
      body: JSON.stringify(body),
      signal: AbortSignal.timeout(timeoutMs),
    });
  } catch (e) {
    return { error: e?.name === 'TimeoutError' ? 'timeout' : 'no connection' };
  }
  if (!res.ok) return { error: `HTTP ${res.status}` };
  let data;
  try {
    data = await res.json();
  } catch (e) {
    return { error: e?.name === 'TimeoutError' ? 'timeout' : 'answer is not JSON' };
  }
  const reply = data?.choices?.[0]?.message?.content;
  if (typeof reply !== 'string' || !reply.trim()) return { error: 'empty reply' };
  // A reply cut at the token limit is not the model's whole answer.
  if (data.choices[0].finish_reason === 'length') return { error: 'reply cut at the token limit' };
  return { reply, usage: data.usage ?? null };
}
