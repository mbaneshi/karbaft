# A home on GitHub: what maps to what, and how a home signs in

**Date:** 2026-12-23 · **Status:** draft for the founder. Design only; nothing is built. It sits on top of the cell design (#816, ADR 0808 there), which already gives each home a repository and a push. GitHub facts were read from GitHub's documents on 2026-12-23; GitHub changes them.

**Rules that do not move.** Our database is the truth and GitHub a mirror. A site keeps working when GitHub cannot be reached, which from Iran may be always; for an `iran` cell GitHub is an optional extra (FD-21). No visitor or customer name, phone, message, order or payment ever goes to GitHub. The founder makes accounts and organisations by hand; no program does.

**This is not free infrastructure.** Running a business's daily work on GitHub's free compute is not allowed, and it is not what we do. GitHub's [terms for Actions](https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features) forbid, on its hosted machines, activity unrelated to producing, testing, deploying or publishing the repository's software project, and forbid a burden out of proportion to the benefit. Our servers do the work. What GitHub honestly gives is a private, versioned copy, review, and tasks.

## 1. What a GitHub part means for a business

A business that needs one repository gets one, inside the founder's organisation. A complicated business gets its own private organisation, with a repository per part (for example `site`, `shop`, `operations`); who may see a part is who may see its repository.

| GitHub part | For the business | Our record or command | Which way | Never there |
|---|---|---|---|---|
| Organisation | one business | the cell tree (#816) | made by hand | members who are customers |
| Repository | the business, or one part of it | the home's `repo/` | out; back only through the inbox | database, files, keys |
| Commit | one set of changes | the event log, by type and id | out | the changed values in the message |
| Issue | a task | **none yet** (the `work` module is designed, not built) | out first | any free text a person typed |
| Pull request | a proposed change waiting for the owner | a proposal in the inbox (ADR 0025, 0037) | in: it becomes a proposal | records with personal data |
| Project | the board | **none yet** (`work`: project) | out | the same as issues |
| Discussion | research and decisions | **none yet** | out | quotes from customers |
| Release | a published version | page and theme versions (ADR 0043); no site-wide "version" record yet | out | generated notes that quote content |
| Check | our own tests of a site | the site's health as the control room reads it | out | request logs, visitor addresses |

Three consequences:

- **Approval stays with us.** Merging on GitHub changes nothing on a site. The content arrives as a proposal, and the approver executes it in the dashboard with their own permissions. This is also necessary: a free organisation has [no protected branches or code owners on private repositories](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches) ([plans](https://docs.github.com/en/get-started/learning-about-github/githubs-plans): "limited feature set"; Team adds them), so GitHub cannot be the gate there.
- **An issue carries no typed text.** A review of record types cannot stop an owner writing a customer's name in a task title. The mirrored issue holds the task's number, a kind from a fixed list, its state and a link to the dashboard.
- **Two parts are harder than they look.** Discussions are written [through GraphQL](https://docs.github.com/en/graphql/guides/using-the-graphql-api-for-discussions); we found no REST way. Projects v2 has [REST for items and fields](https://docs.github.com/en/rest/projects), but we found none that creates a project. Both come last.

**Event driven.** What starts work on GitHub is our event log, not a watcher on files: a change commits a few minutes later (ADR 0808, point 5). Coming back, start by polling. A GitHub App has [one webhook](https://docs.github.com/en/webhooks/types-of-webhooks), a home is not reachable from outside, and [failed deliveries are not retried](https://docs.github.com/en/webhooks/using-webhooks/handling-failed-webhook-deliveries).

## 2. How a home signs in

**A home is not a GitHub user.** One person may keep [one free account and one machine account](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service), and "accounts registered by bots or other automated methods are not permitted". So there is nothing to sign each home in to.

**A GitHub App gives short tokens.** `gh` then works on a home with no sign-in: it uses [`GH_TOKEN`](https://github.com/cli/cli/blob/trunk/pkg/cmd/root/help_topic.go) when set, and git accepts the same token [as the password](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/authenticating-as-a-github-app-installation).

1. The founder registers one App and installs it on each organisation ([organisation owners install](https://docs.github.com/en/apps/using-github-apps/installing-a-github-app-from-a-third-party)), on selected repositories.
2. The App's private key lives in one place: a **token desk**, a small service of ours in the control room. No home ever holds it. The key [does not expire](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/managing-private-keys-for-github-apps) until revoked.
3. A home asks the desk, signing the request with its cell key. The desk looks up that home's repository in its own list, never taking a name from the request.
4. The desk asks GitHub for a token [for that one repository with only the permissions needed](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app). Asking without naming them gives everything the installation has, so the desk always names both. It lasts 1 hour.
5. **Refused** (by the desk or GitHub: suspended installation, repository not in it, permission missing, rate limit): the home keeps its commits, waits (as long as `retry-after` says, else longer each time), and the dashboard says "not copied to GitHub since …". The site is unaffected. It never falls back to a wider token.

**What this changes in ADR 0808.** Point 8 there says no token that reaches every repository is stored on a host. The App's key is exactly such a secret. Keep **pushing with a deploy key per home**, as 0808 says, and use the App only for what a key cannot do (issues, pull requests, checks, releases). Then a stolen desk key is still serious, but the copy of every home does not depend on it.

### Limits

| What | Number | Source |
|---|---|---|
| Requests per installation (one per organisation) | 5,000 an hour, growing to at most 12,500 | [rate limits](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api) |
| Things created (issues, comments and so on) | 80 a minute, 500 an hour; some endpoints lower | same |
| Free organisation, hosted compute for private repositories | "$12 USD" a month in the documents; the pricing page says 2,000 minutes | [plans](https://docs.github.com/en/get-started/learning-about-github/githubs-plans), [pricing](https://github.com/pricing) |
| Free organisation, packages and artifacts | 500 MB, one shared pool | [billing](https://docs.github.com/en/billing/concepts/product-billing/github-packages) |
| Repository size | ideally under 1 GB | [large files](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github) |
| New organisation by API | no REST endpoint on github.com (Enterprise Server has one) | [organisations](https://docs.github.com/en/rest/orgs/orgs) |
| New repository by the App | possible, needs administration rights; then added to the installation | [repositories](https://docs.github.com/en/rest/repos/repos#create-an-organization-repository) |

All homes in the founder's organisation share one allowance. [Acceptable use](https://docs.github.com/en/site-policy/acceptable-use-policies/github-acceptable-use-policies) bans "automated excessive bulk activity" and fake accounts; GitHub may suspend or throttle. So: batch commits, create only what a person would read, and never use Actions to run a business's work.

**Not confirmed by the documents, to try in a test organisation first:** check runs on a private repository of a free organisation; the exact refusal for a suspended installation or a repository outside it.

## 3. The smallest first slice

One home of the founder's own, one private repository made by hand, the export pushing to it with a deploy key (K1, in #816's plan). Then one App and **one check** on each pushed commit: "the site answers and its pages render". It sends no personal data, needs no new record type, and proves the token flow and the refusals before anything depends on them. With one home, the desk is one job on that host.

## 4. What you do by hand, once

For the first trial, in this order. Screen names are from GitHub's documents, which we did not check against the live screens. No secret is written here or sent to anyone.

**You need first:** your own GitHub account with a verified email. Owning an organisation with repositories makes the account [subject to two-factor sign-in](https://docs.github.com/en/authentication/securing-your-account-with-two-factor-authentication-2fa/about-mandatory-two-factor-authentication); set it up when asked, or access stops after the grace period.

| Step | What you see | How long it holds |
|---|---|---|
| 1. [The organisation](https://docs.github.com/en/organizations/collaborating-with-groups-in-organizations/creating-a-new-organization-from-scratch) | your picture (top right) → **Settings** → **Organizations** → **New organization** → choose the free plan and follow the prompts | until you delete it |
| 2. [The private repository](https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-new-repository) | **+** (top right) → **New repository** → **Owner**: the organisation → a name → visibility **Private** → **Create repository** | until you delete it |
| 3. [The deploy key](https://docs.github.com/en/authentication/connecting-to-github-with-ssh/managing-deploy-keys) | the repository → **Settings** → **Deploy Keys** → **Add deploy key** → a title; paste the **public** line into **Key** → tick **Allow write access** → **Add key** | no expiry date; stays when its creator leaves; ends when you delete it |
| 4. [The App](https://docs.github.com/en/apps/creating-github-apps/registering-a-github-app/registering-a-github-app), later | organisation **Settings** → **Developer settings** → **GitHub Apps** → **New GitHub App** → name, homepage, webhook **Active** unticked, permissions, **Only on this account** → **Create GitHub App**. Then its [private key](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/managing-private-keys-for-github-apps) (a file downloads), then [**Install App**](https://docs.github.com/en/apps/using-github-apps/installing-your-own-github-app) → **Only select repositories** | the private key [does not expire](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/managing-private-keys-for-github-apps); each token made with it lasts 1 hour |

- **The key pair for step 3 is made on the home**, not on your computer. You are shown only the public line. The private half never leaves the home.
- A write deploy key has wide rights on its repository (GitHub compares it to an administrator's), but only on that one.
- If step 3 is refused: GitHub says new organisations may [forbid deploy keys](https://docs.github.com/en/organizations/managing-organization-settings/restricting-deploy-keys-in-your-organization). Turn them on under the organisation's **Settings** → **Member privileges** → **Deploy keys** → **Enabled**. That page is written for paid plans; whether it applies to a free one is not confirmed.
- The App's key file is the one thing to guard. It goes to the token desk only, never into a chat or a repository.

**From the kernel:** nothing for the check or the desk. Export and its trigger are K1's work. The signed request of step 3 needs the cell key from #816, not before a second home. Issues and boards wait for the `work` module.
