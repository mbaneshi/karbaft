-- How many pictures a model call sent (the assistant reads a picture).
ALTER TABLE ai_invocation ADD COLUMN images INTEGER NOT NULL DEFAULT 0;
