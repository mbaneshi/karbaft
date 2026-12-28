# Node 26 for a machine that shares a release check

Without it a part is recorded green and the judge still does not count it for a release. Tried again on a cloud machine at 05:37 UTC;
nodejs.org is an allowed host.

```bash
V=v26.15.1; D=$HOME/node-$V; mkdir -p "$D" && cd "$D" &&
curl -sSfO https://nodejs.org/dist/$V/node-$V-linux-x64.tar.xz && curl -sSfO https://nodejs.org/dist/$V/SHASUMS256.txt &&
grep " node-$V-linux-x64.tar.xz\$" SHASUMS256.txt | sha256sum -c && tar -xJf node-$V-linux-x64.tar.xz --strip-components=1
```

Expected sha256: `382e7f8a496c242fcfa2063d23d7904cb5b0629a6cb059e26548f047511e41ae`. pnpm stays the machine's own; put it beside node:

```bash
mkdir -p "$HOME/node-bin" && ln -sfn "$(command -v pnpm)" "$HOME/node-bin/pnpm"
```

In the same shell, just before every `mac-check` (a new shell forgets it):

```bash
export PATH="$HOME/node-bin:$HOME/node-v26.15.1/bin:$PATH"; node --version; pnpm --version
```

The first line must say v26.15.1. After the first part, look at `node=` in its `.result` file before the rest runs.

Before each start also: `docker info` answers (browser parts), 10 GB free, `git merge-base --is-ancestor origin/dev HEAD`.
