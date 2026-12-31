# Scenarios for a run by use

`sites.py` starts the old and the new program with the same made-up config, a stand-in model and recording servers.
`mcp.py`: keys and MCP (17 steps). After `scripts/by-use <old> <new> --features=…,mcp --dashboard=none`:

    OLD_KARB=target/by-use/karb-<old> NEW_KARB=target/by-use/karb-<new> python3 docs/operations/by-use/mcp.py

It compares every answer after replacing ids, times and keys. Ports 18191, 18192, 18196, 18197, 18291, 18292.

`row.py`: chat in the dashboard and from a chat app, both engine settings, repeats, two at once, agents stopped mid-turn, a failing provider, files and pictures, an empty wallet (255 steps). Run the same way, with `BY_USE_WORK=<empty folder>`; it needs `content` in the features.
