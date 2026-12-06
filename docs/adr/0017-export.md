# 0017 — Every site is exportable · one-way

**Decision.** A site exports completely (JSON + files), and `export manifest` writes its configuration back to YAML. Backup = copying the data directory.
**Why.** The data belongs to the customer; trust and backups depend on it.
