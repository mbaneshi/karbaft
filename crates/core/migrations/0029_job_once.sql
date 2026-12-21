ALTER TABLE job_state ADD COLUMN lane TEXT NOT NULL DEFAULT 'default' CHECK (lane IN ('default','network','heavy'));
