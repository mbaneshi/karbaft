-- The view an assistant's reply carries (UI primitives stage 6b-3): a JSON
-- view tree as the kernel checked it. It holds types, words, binds and
-- paths, never a value read from the business's data. NULL: text alone.
-- Owner data like `content`: it goes with its message.
ALTER TABLE agent_message ADD COLUMN view TEXT;
