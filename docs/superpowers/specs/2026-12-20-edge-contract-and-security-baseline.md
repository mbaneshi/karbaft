# Spec: the edge contract and security baseline (Karbaft secures itself, whatever sits in front)

**Status:** draft, for the founder's review. Nothing here is built. **Decision owner:** the founder. **Related:** ADR 0020 and FD-5 (Caddy on hosts we provision; Traefik on arvan-box), ADR 0029 (foreign lane, consent-gated tags), `2026-12-20-foreign-host-as-second-arvanbox.md`.

## 1. Intent

The founder's words (2026-12-20): with no CDN or proxy in front (DNS only), we must secure the application ourselves, in Karbaft's core, for every site and not only the first foreign client. A proxy of our own is a plausible future step.

So security must not depend on which proxy fronts the app. Karbaft states an **edge contract**: what the app does itself, and what any proxy in front must do. A test suite checks the contract against every proxy we use. Caddy today, Traefik on arvan-box, our own proxy later: all must pass the same tests.

## 2. Verified current state (2026-12-20, from the code; a quick search, not an audit)

| Fact | Where | Consequence |
|---|---|---|
| No server crate sets `Content-Security-Policy`, `Strict-Transport-Security` or `X-Frame-Options`. | search over `crates/` | Any such header today comes only from proxy configuration, and is lost when the proxy changes. |
| The visitor key for form limits is the **last** `X-Forwarded-For` entry, else the socket peer. There is no setting for which proxies to trust. | `crates/server/src/forms.rs` (`forwarded_for`, `ClientKey`) | Correct behind one proxy that appends the real address. With no proxy in front, a client can send its own header and pick its own key, which defeats the per-address limit. |
| `health.rs` also reads forwarding headers to detect proxied requests. | `crates/server/src/health.rs` | A second place that interprets the same headers. |
| Body limits exist on some routes (booking, public). | `booking.rs`, `public.rs` | No site-wide default was found. |
| Wrong-code throttles exist for booking and phone sign-in. | `booking.rs`, `phone_signin.rs`, `wording.rs` | Admin password login lockout was **not found** by search; to audit (E0). |

## 3. Goals, non-goals, anti-goals

**Goals**
1. The app derives the client address from one resolver that trusts only configured proxies.
2. The app emits its own security headers, with the consent-gated foreign tags of ADR 0029 allow-listed per site.
3. Request size, time and attempt limits have safe defaults, and admin login is throttled.
4. A black-box test suite, `edge-check`, passes or fails any proxy against the contract.
5. Proxy configuration for Caddy and Traefik is generated from one source and kept thin.
6. A short host baseline exists as a runbook.

**Non-goals**
- Building our own proxy now. This spec only makes it testable later.
- A web application firewall or bot management product.
- Changes to the Iran lane's provider and script rules.

**Anti-goals** (a failure even if it works)
- A header or limit that exists only in one proxy's configuration.
- A foreign script reaching an `iran` site.
- The contract needing a particular proxy's features.

## 4. Approaches

1. **App-owned contract plus a thin proxy (recommended).** Security lives in the server crate; the proxy does TLS, compression and logging. Cost: code and tests in the server. Benefit: portable, and the future own proxy has a target.
2. **Proxy-owned configuration (status quo).** Cheapest now. Fails the founder's requirement: it silently weakens when the proxy changes or is absent.
3. **Write our own proxy first.** Too large for the need, and it would have no contract to be tested against.

## 5. Design

### 5.1 One client-address resolver
A single function used by forms, booking, sign-in, logging and health. Site configuration gains `trusted_proxies` (a list of address ranges, default empty). If the socket peer is not trusted, the peer address is the client. If it is trusted, take the rightmost forwarding entry that is not itself trusted. Forwarding headers from untrusted peers are ignored. Test: a forged header from an untrusted peer does not change the key.

### 5.2 Security headers from the app
A response layer sets: `X-Content-Type-Options`, a framing rule (deny on the admin, same-origin elsewhere unless configured), `Referrer-Policy`, a minimal `Permissions-Policy`, and `Strict-Transport-Security` only when the request is known to be HTTPS (peer is a trusted proxy that says so, or the site is configured as HTTPS-only). A Content-Security-Policy is built from site configuration: self by default, plus an explicit per-site list of script, connect and image sources for foreign-lane tags (ADR 0029 point 4). An `iran` site cannot list any. Rollout: report-only first, enforce after a clean soak.

### 5.3 Limits and login protection
Defaults for request body size, header size, read and write time, and per-address connection count, overridable per route. Admin password login gets attempt throttling with backoff, using the 5.1 key. An optional admin address allow-list in site configuration. Existing form and booking limits keep working on the new key.

### 5.4 Edge-contract tests (`edge-check`)
A black-box command, run as `karb-ctl edge-check <base-url>` or in CI against a local proxy. It asserts: headers present on public, admin and error responses; a forged forwarding header does not evade a limit; plain HTTP redirects to HTTPS; unknown host names get no site; oversized and slow requests are cut off; admin login is throttled; cookies carry `Secure`, `HttpOnly` and `SameSite`; the TLS versions offered are modern. It is the acceptance test for any proxy.

### 5.5 What a proxy must do (the other half of the contract)
Terminate TLS (1.2 or newer) and speak HTTP/2; overwrite, never trust, inbound forwarding headers from the public side; set the protocol header for the app; refuse unknown names; log requests; stay out of the app's headers and limits. Caddy and Traefik configurations are generated from one template and checked by 5.4. Per-site configuration lives in separate small files so one site's change cannot break another.

### 5.6 Host baseline (runbook, no secrets or addresses in the repository)
Management access only over the private network; automatic banning of repeated failures; application processes bound to loopback; per-instance sandboxing and memory caps (existing units); regular updates; encrypted backups (RFC Q9). Exact settings live with the operator, not in this repository.

### 5.7 Our own proxy, later
A future proxy is acceptable when it passes 5.4 and meets the contract in 5.5. No decision is taken here.

## 6. Slices (one issue and one draft PR each; founder's go before anything touches a host)

| Slice | What | Acceptance |
|---|---|---|
| E0 | Audit: admin login throttle, limits, cookie flags, error pages, cross-origin rules | A short written list of gaps with severities |
| E1 | `trusted_proxies` and the single resolver | Forged-header test passes; existing form limits unchanged behind one trusted proxy |
| E2 | Security headers and per-site CSP (report-only) | Header tests; a test pins that an `iran` site lists no foreign source |
| E3 | Default limits and admin login throttle | Limit and throttle tests |
| E4 | `edge-check` | Runs green against Caddy locally; red when a header is removed |
| E5 | Generated Caddy and Traefik templates | Both pass `edge-check` |
| E6 | Host baseline runbook | Reviewed by the founder |

These changes belong in the server crate. By the rule in ADR 0024, only a change under `crates/core/src` or `crates/core/migrations` needs the founder's own `core-change` label; if any slice has to touch those paths, that PR waits for the founder's label.

## 7. Interim for the first foreign preview (before E1 to E5 land)
The proxy sets the headers and overwrites the visitor address; the preview has a long random login; unknown names get no response; the live site keeps its Cloudflare-only guard; the host baseline in 5.6 is done first. Exposure happens only after that, and only with the founder's go.

## 8. Risks

| Risk | Mitigation |
|---|---|
| A strict CSP breaks pages or tags | report-only first; per-site allow-list; soak |
| Trusting the wrong proxy range | default empty; tests; configuration reviewed at provisioning |
| Contract and proxy templates drift | `edge-check` in CI against the generated templates |
| Limits block legitimate bulk visitors | defaults are overridable per route; measured on the preview first |

## 9. Open questions for the founder
1. Accept the app-owned contract (approach 1)? Recommended: yes.
2. CSP rollout: report-only for two weeks, then enforce? Recommended: yes.
3. Admin address allow-list: optional (recommended) or required on the foreign lane?
4. Timing of our own proxy: after E5, or not planned? No default; your call.

## 10. Left to the builder
Resolver data structures, header values and exact limit numbers, the `edge-check` test harness, and the template generator.
