# Can a cloud session push a ref outside refs/heads? (2026-12-28)

**No, not this one.** Tried once, with the founder's go, 00:21 UTC:
`git push origin 3dfeb0f0d:refs/check-results/probe/ci-throughput` (one empty commit).

```text
error: RPC failed; HTTP 403 curl 22 The requested URL returned error: 403
send-pack: unexpected disconnect while reading sideband packet
fatal: the remote end hung up unexpectedly
```

`git ls-remote` shows no such ref before or after, so nothing was left in the repository. Pushes to
this session's own branch worked minutes earlier with the same access. Not known: whether
the 403 comes from the session's git gateway or from GitHub, and whether other sessions get the same.
No other way was tried.
