# OpenRouter as an AI provider

OpenRouter speaks the OpenAI chat-completions format, so the existing OpenAI-compatible provider serves it. No new provider crate is needed.

## What works with configuration alone

An `[[ai]]` entry with:

- `api_base = "https://openrouter.ai/api/v1"`
- `model`: the vendor-prefixed name, for example `openai/gpt-4o-mini`
- the key, sent as a bearer token

The ai contract suite passes against a fake server at that path (`crates/providers/openai_compat/tests/openrouter.rs`). The model named in the answer is the one that answered, and OpenRouter can name a fallback there; it is recorded as given.

## What the provider crate gained

- **Privacy settings in the body.** `OpenAiCompat::extra_body` adds fixed keys to every request. For a site that holds client data: `{"provider": {"zdr": true, "data_collection": "deny"}}` restricts routing to providers that do not keep or train on prompts. The keys the provider owns (`model`, `messages`, `tools`, `response_format`, `stream`) cannot be set this way.
- **402 is out of credit.** It maps to the same quota error as 429, so a caller fails over to the next provider.

## Not done yet

- An `[[ai]]` config key that carries the extra body, and reading the key from a key file instead of the config text: both are config changes in core, tracked in the foreign-provider config issue.
- One real call with a real key. It is the owner's: a short prompt, then check the answering model and the cost in the OpenRouter dashboard.
- Confirm against OpenRouter's current documentation that the privacy keys are still named as above before relying on them.
