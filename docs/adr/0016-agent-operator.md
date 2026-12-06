# 0016 — The agent is a primary operator · one-way for the path

**Decision.** The dashboard is one client among several; the agent works through the same Commands, permissions and history as a person (0006). Built in wave 1:
1. **Changesets.** An agent's `Ask` command becomes a changeset: preview, diff, approve, apply, undo.
2. **Everything is versioned data** (content, settings, themes, workflows, schemas), so customization is always reversible.
3. **Business brain.** A structured profile of the business (services, prices, area, tone, FAQs, audience) that the agent always reads first.
4. **Skills as data.** Repeatable workflows with a trigger, steps and approval points ("new lead → reply in 5 min → follow up after 2 days").
5. **Built-in MCP server, model-agnostic.** AvalAI or a local model for customers; no customer depends on a provider that doesn't serve Iran.
6. **Customization ladder:** settings → block layout → data schema → hooks → fork. The agent stays on the first three and never writes code.
**Stop rule.** If a real site can't take one lead from capture to contract within 60 days of wave 1 starting, stop adding modules.
