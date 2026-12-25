-- A used setup link stays as a row (#355): `redeemed_at` is when the owner
-- set a password with it. The site can then tell an owner who signed in
-- from one whose link never arrived, and send a new link only to the second.
-- Rows from before this migration were removed on use, so an owner who
-- signed in earlier has no row and gets no new link either.
ALTER TABLE setup_link ADD COLUMN redeemed_at TEXT;
