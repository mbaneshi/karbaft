# Deploying ground

One binary, one site per process. Every site has its own config file, its own
data directory (SQLite lives there) and its own port. Several sites can share a
machine; Caddy in front routes each domain to its port and handles TLS.

## Config

Copy `site.toml.example` to `/etc/ground/<site>.toml` and set `data_dir`,
`bind` and `base_url`. Then, once per site:

```sh
ground migrate --config /etc/ground/<site>.toml
printf '%s\n' "$PASSWORD" | ground user add --config /etc/ground/<site>.toml --username admin --role admin
```

The password is read from stdin, never from the command line, so it doesn't
end up in shell history or `ps`.

## Two targets

| Target | Where | How it runs | Command |
|---|---|---|---|
| `cloud` | ArvanCloud VM | Docker container behind Caddy | `deploy/deploy.sh cloud <site>` |
| `onprem` | Mini PC in the business | static musl binary + systemd | `deploy/deploy.sh onprem <site>` |

Both read the machine's address from `deploy/<site>.env` (copy
`site.env.example`; the real file is gitignored).

### cloud

`deploy.sh cloud` builds the image for `linux/amd64`, pushes it to `IMAGE`,
then on the VM replaces the `ground-<site>` container. The container:

- mounts `/etc/ground/<site>.toml` as its config and `/var/lib/ground/<site>`
  as `/data` (set `data_dir = "/data"` and `bind = "0.0.0.0:<port>"` in that
  config);
- runs as uid 65532, so the data directory must be writable by it:
  `sudo install -d -o 65532 -g 65532 /var/lib/ground/<site>`;
- publishes the port on `127.0.0.1` only. Caddy is the only public entry;
  see `Caddyfile.example`.

The image is `FROM scratch`: the binary alone, with no shell and no OS.

### onprem

`deploy.sh onprem` builds the static binary for `ARCH` (`x86_64` or
`aarch64`; install the matching `rustup target add <arch>-unknown-linux-musl`
and a musl linker), copies it and `ground.service` to the machine, and
restarts `ground@<site>`. The unit runs under a throwaway system user with a
hardened sandbox; systemd creates `/var/lib/ground/<site>` for it.

## Measuring

The success metric is monthly infra cost and RAM per site. After a deploy:

```sh
ps -o rss= -p "$(pgrep -f 'ground serve' | head -1)"   # resident memory, KiB
```

Record idle RSS and RSS under light load in `docs/metrics.md`.
