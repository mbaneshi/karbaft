# webcad lab: acceptance checklist (Task 1.3)

Run against the lab site (`https://lab.sample-customer-41.example/cad/`) after the runbook is done. Claude drives the browser; the founder types the SMS code. Record pass/fail and a screenshot per line in `lab-acceptance-results.md`. Any FAIL blocks the cutover.

## A. Deploy facts
- [ ] `curl -sI https://lab.sample-customer-41.example/cad/` signed out -> 303 to `/u/sign-in` (not 200, not 404).
- [ ] `curl -s https://lab.sample-customer-41.example/cad/version.json` signed out -> not served (gate). Signed in -> JSON; note `backendHost` (was `null` in the staged bundle; confirm Karbaft mode does not need a value).
- [ ] Binary reports the `cad` feature (`karb --version` suffix `-f.leads.cad`).
- [ ] Every asset URL on the page starts `/cad/` (network panel: no 404, no request to `app.webcad.ir` or Supabase).
- [ ] After the streaming/ETag change ships: second load answers `304` for `_app/immutable/*`; `index.html` is `no-cache`.

## B. Sign-in
- [ ] SMS code arrives on a real phone; sign-in lands on `/cad/`.
- [ ] Wrong code refused; the daily code limit message appears after the limit.
- [ ] Sign out, then `/cad/deep/link` -> sign-in; after sign-in returns to the app shell.

## C. Drawing cycle (cloud storage)
- [ ] New drawing, draw 3 entities, Save to cloud; reload the page; Open from cloud shows it, entities intact.
- [ ] Save As (new name) and Replace (same name) both work; no duplicate rows.
- [ ] Open a drawing exported from old webcad (from the safety export) and a DXF file; both render.
- [ ] Largest real file (1.3 MB project) saves and reloads.
- [ ] Local-only drawing and recovery copy: sign out, sign back in; the recovery copy is still offered; nothing deleted, only hidden per member.

## D. Limits (hit each once; expect a clear message, no crash, no data loss)
- [ ] File over 10 MiB refused.
- [ ] Empty file refused.
- [ ] 1000-file and 100 MiB total limits (script it; do not click 1000 times).
- [ ] 120 uploads/hour limit.
- [ ] Listing with 200+ files pages correctly (needs the `limit=200` fix; the client then no longer needs 199).
- [ ] Slow upload (throttle the network to "slow 3G"): finishes, or fails with the timeout message after the fix lands; never hangs.

## E. Safety
- [ ] Backup (`karb-ctl backup lab`), delete one test drawing, restore, drawing is back.
- [ ] A private file is not reachable by another member or signed out (second phone/account).
- [ ] `/etc/karb/lab.toml` has `[apps]` pointing at the bundle dir only; boot log shows no private-data warning.
- [ ] Logs: no per-request error flood; no secrets in the log.

## F. Browser matrix
- [ ] Chrome and Safari (Mac), one phone browser: sign in, open, save.

## Exit
All lines PASS, or each FAIL has an owner and a ruling. Then go to the RFC (Phase 4).
