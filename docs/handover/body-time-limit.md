# A request's body has a time limit

`crates/server/src/body_time.rs`, one layer outside all others, so every route
has it: the server's own and the modules'.

| Number | Why |
|---|---|
| 30 s of silence | a mobile line may stop for some seconds and come back |
| 30 s for any body | ample for a small form (64 KiB has 38 s in all) |
| and 1 s for every 8 KiB received | far under a poor line, so an upload gets time in proportion to its size (10 MiB sent in pieces has 22 minutes) |

Past it: 408, `request.body_timeout`, `connection: close`. Only the time the
server waits for the sender is added up; its own work between two reads is not
the sender's. `/v1/storage/small` reads through `Files::read_upload_body` and
keeps its shorter times (20 s of silence, 120 s in all) and its own code, so the
22 minutes are not true there. `karb-hub` and `karb-agent` are servers of their
own and do not pass this layer.

Test: `cargo test -p karb-server --test body_time`, over a real socket. Run with
it: `storage_api`, `addresses`, `forms`, `sample_site`, `boundary_ratchet`,
`docker_embeds`, the core guards, clippy, the leads build. Not run: the server's
other tests, the 22 parts.
