# 0014 — Identity · two-way

**Decision.** Users live per instance (one instance per site). Phone + OTP becomes the login key when the SMS driver lands (M4). A national ID, if ever stored, is an encrypted sensitive attribute, never a key. One person working with several businesses (an accountant with five clients) is solved later by SSO across instances (Kanidm is parked).
**Why.** Per-instance databases keep this reversible: an SSO layer can map identities onto existing user rows.
