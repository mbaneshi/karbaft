# A restart behind Caddy: how long visitors are away

**The guess is right.** With `health_uri` and no `health_interval`, Caddy 2.6.2 asks once every 30 seconds. If that one question falls into the restart, the site stays down until the next one, although the program is ready. The smallest change that wins is one line: `lb_try_duration 30s` in place of `health_uri /healthz`. With it no visitor saw an error in 20 restarts.

Measured on a cloud machine with Caddy 2.6.2 (the release from GitHub), karb v0.18.50 with karbaft.ir's feature list, and a fresh site. No server was touched. The block on the server was rebuilt from its description, not read.

## Ten restarts each

A visitor comes every half second on a new connection. The ten restarts are spread evenly over Caddy's 30 second clock, and all variants stand in front of the same restart. "Away" runs from the first visitor with an error to the last.

**Plain restart**, program away 0.8 to 1.4 s:

| Variant | Away, mean | Away, worst | Visitors with an error, mean | Worst | Longest wait |
|---|---|---|---|---|---|
| 1. as today, `health_uri` | 4.1 s | **31.0 s** | 8.1 | 62 | 0.1 s |
| 2. without `health_uri` | 1.1 s | 1.5 s | 2.1 | 3 | 0.1 s |
| 3. without it, `lb_try_duration 10s` | 0 | 0 | 0 | 0 | 1.6 s |
| 4. `health_uri`, `health_interval 2s` | 2.0 s | 3.0 s | 4.0 | 6 | 0.1 s |
| **5. without it, `lb_try_duration 30s`** | **0** | **0** | **0** | **0** | 1.6 s |

**Like an upgrade**, 12 s between stop and start, program away 12.5 to 12.7 s:

| Variant | Away, mean | Away, worst | Visitors with an error, mean | Worst | Longest wait |
|---|---|---|---|---|---|
| 1. as today, `health_uri` | 21.9 s | **40.0 s** | 43.9 | 80 | 0.1 s |
| 2. without `health_uri` | 12.8 s | 13.0 s | 25.6 | 26 | 0.1 s |
| 3. without it, `lb_try_duration 10s` | 2.8 s | 3.0 s | 5.6 | 6 | 10.2 s |
| 4. `health_uri`, `health_interval 2s` | 13.6 s | 15.0 s | 27.3 | 30 | 0.1 s |
| **5. without it, `lb_try_duration 30s`** | **0** | **0** | **0** | **0** | 13.2 s |

- Variant 5 is my addition: 10 s is shorter than an upgrade, so variant 3 still shows errors there.
- `lb_try_duration 30s` with `health_uri` kept is not enough: worst case 20 visitors with an error, because Caddy does not ask the program while it holds it for down. With `health_interval 2s` as well there were none, but that is three lines instead of one.
- The harm is a matter of luck: today's block added 27 to 30 s in the worst case. The longer the program is away, the more likely it is.

## The change

```diff
 	reverse_proxy 127.0.0.1:PORT {
-		health_uri /healthz
+		lb_try_duration 30s
```

What it does: when nothing listens on the port, Caddy tries again every quarter second for up to 30 seconds, and the visitor waits instead of getting an error. A form sent during the restart was also held and delivered, 10 of 10. Caddy repeats a POST only when no connection could be made, so nothing is sent twice.

What it costs: if the program is really dead, a visitor waits 30 s for the error instead of getting it at once, and so does an outside monitor. With one single upstream, `health_uri` gives nothing in return: there is no second one to send visitors to.

## The two files in the repository

Neither has `health_uri`, so neither has the 30 second fault. They behave as variant 2: an error for as long as the program is away. The same line helps there too, but it is an improvement, not a repair.

```diff
--- a/deploy/karb-provision
+++ b/deploy/karb-provision
@@ the staged web-server block
 	reverse_proxy 127.0.0.1:$port {
+		lb_try_duration 30s
 		header_up X-Forwarded-For {remote_host}
--- a/deploy/Caddyfile.example
+++ b/deploy/Caddyfile.example
@@ both sites
-	reverse_proxy 127.0.0.1:8081
+	reverse_proxy 127.0.0.1:8081 {
+		lb_try_duration 30s
+	}
```

Caddy 2.6.2 accepts both forms (`caddy validate`).

## Where 9 seconds of stopping can come from

By reading v0.18.51, with four stops measured on v0.18.50. The server's own log was not seen.

1. On SIGTERM the port closes at once, so visitors are away from the first moment. Then the program waits for requests still open, with no deadline of its own.
2. Then it writes the counted visits in two transactions, one after the other. Each may wait 5 s for its turn and 5 s for SQLite's lock, plus the disk itself.
3. Background work (jobs, the readiness write) is not stopped and competes for the same single write lock. A readiness write that timed out means that a write took over 2 s at that moment, so 2 is the likely cause.
4. Measured: idle 0.1 s; a lock held 4 s by another process, 4.1 s and nothing lost; held 20 s, **10.1 s, and both writes failed**, so those counts were lost. The 9 s fit two slow writes in a row.
5. Shorter without losing a write: write the counts once while the port is still open, then stop the background work, close the port, and write the small rest in one transaction instead of two. A deadline for open requests belongs there too, before the last write.

To settle it, compare the times of "shutting down", "analytics flushed" and systemd's "Stopped": time before "analytics flushed" is 1 or the first write, time after it is the second.

One point for session 5.

## Run it again

```
python3 2026-12-28-restart-behind-caddy.py OUT KARB CADDY 0 10     # plain restart
python3 2026-12-28-restart-behind-caddy.py OUT KARB CADDY 12 10    # like an upgrade
```
