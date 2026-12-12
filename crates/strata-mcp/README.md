# strata-mcp

An [MCP](https://modelcontextprotocol.io) server that lets AI assistants read
and edit StarCraft II maps with Strata. It works two ways:

- **Live**: the Strata editor you have open (web or native) connects to
  strata-mcp, and the assistant's tool calls edit that map in front of you.
  Every change is one undo step, labeled AI in History.
- **Headless**: with no editor connected, tool calls edit a map held by the
  server, which it opens from and saves to disk.

`editor_status` tells the assistant which one is active.

## Set up

Build and install from the repository root:

```sh
cargo install --path crates/strata-mcp
```

Then register it with your client.

**Claude Code**

```sh
claude mcp add strata -- strata-mcp
```

**Claude Desktop**: add this to `claude_desktop_config.json` and restart:

```json
{
  "mcpServers": {
    "strata": { "command": "strata-mcp" }
  }
}
```

**Other clients (Streamable HTTP)**: run `strata-mcp --http 127.0.0.1:7341`
and point the client at `http://127.0.0.1:7341/mcp`.

## Edit live in the editor

1. Your AI client starts strata-mcp. On start it prints a session token to
   stderr (your client's MCP log) and saves it to the token file:
   `%LOCALAPPDATA%\strata-mcp\token` on Windows, `~/Library/Caches/strata-mcp/token`
   on macOS, `$XDG_RUNTIME_DIR/strata-mcp/token` (or `~/.cache/...`) on Linux.
   The token is reused across restarts; `--new-token` makes a new one.
2. In Strata, open the **AI link** panel (View menu).
   - Native editor: leave Token empty and click **Connect**. It reads the token file.
   - Web editor: paste the token and click **Connect**, or open Strata with
     `?mcp=TOKEN` in the address.
3. The status pill reads "Connected to strata-mcp vX". With **Connect
   automatically** on, the editor reconnects with backoff when the server
   restarts.
4. **Allow AI edits** controls whether the assistant may change the map.
   When it is off, reads still work and every edit is refused with an error
   the assistant sees.

When a gesture or property edit is in progress, retry writes once it ends.
If the map changes during a live save, the file contains the earlier snapshot.
The result includes a warning and the editor keeps the newer changes unsaved.

The activity log in the panel lists every request (tool, result) and shows
its JSON when clicked.

Browsers pause background tabs, so keep the Strata tab in front while the
assistant works. A request that arrives while the tab is hidden is refused
straight away with an explanation instead of hanging. Requests time out after
20 seconds.

## Command line

```
strata-mcp [--http ADDR] [--ws ADDR | --no-live] [--map PATH]
           [--token TOKEN] [--new-token] [--allow-origin ORIGIN]... [--quiet]
```

| Option | Meaning |
|---|---|
| (none) | MCP over stdio; live link on `ws://127.0.0.1:7342` |
| `--http ADDR` | Serve Streamable HTTP at `http://ADDR/mcp` instead of stdio (loopback only) |
| `--ws ADDR` | Live-link address (loopback only) |
| `--no-live` | Do not listen for editors; headless only |
| `--map PATH` | Open a `.SC2Map`, map folder or `.strata.json` at start |
| `--token TOKEN` | Fixed live-link token (16+ letters, digits, `-`, `_`) |
| `--new-token` | Replace the saved token with a fresh random one |
| `--allow-origin ORIGIN` | Also accept browser connections from this origin, e.g. where you host the web app (repeatable) |
| `-q`, `--quiet` | No logging |

stdout carries the stdio transport; all logging goes to stderr. If the
live-link port is taken (for example by a second strata-mcp), the server
keeps running headless and `editor_status` says why.

## Tools

Coordinates are world units, one per terrain cell. (0, 0) is the south-west
corner; x grows east and y grows north. The default starting height is 12
(cliff level 2). Each cliff level adds 2 units. Facing is in degrees,
counter-clockwise from east.

| Tool | What it does |
|---|---|
| `editor_status` | Where calls go (editor or headless), allow-edits state, map and save state |
| `map_summary` | Name, size, players, object/trigger/data counts, terrain overview, problems |
| `map_new` | Start a flat map with `base_level` 0–15. Use `melee_bases: true` for a playable pair of starts or `melee: false` for an empty trigger library |
| `preview_edits` / `apply_edits` | Simulate up to 32 edits with validation, then apply together as one undo step |
| `map_open` | Open a `.SC2Map`, map folder or `.strata.json` from disk |
| `map_save` | Save to `.SC2Map`, a map folder or `.strata.json` |
| `render_map` | A picture of the map from above (PNG image content): terrain, cliffs, water, bases, resources, units by owner, start locations, regions, grid; whole map or a rect |
| `terrain_brush` | Raise, lower, smooth, flatten, noise, paint, erase, cliff, pathing along a stroke or inside a rectangle |
| `terrain_stats` | Height, cliff, texture and pathing statistics for the map or a rect |
| `sample_height` | Height, cliff level, texture weights and pathing at points |
| `add_texture_layer` | Add a texture layer (max 8) to paint with |
| `place_object` | Place a unit, doodad or point |
| `place_objects` | Place many objects in one undo step (all or nothing) |
| `scatter_objects` | Random doodads (or units) over a region or rect: count or density, spacing, scale range, seed |
| `mirror_map` | Copy one half onto the other (rotate 180, mirror X or Y): terrain, objects, player swap, start locations |
| `make_ramp` | Walkable slope between two cliff levels |
| `check_path` | Whether ground units can walk between two points, with the route |
| `move_object` | Move an object |
| `set_object_property` | Change owner, facing, scale, name or type |
| `delete_objects` | Delete objects by id |
| `list_objects` | Find objects by kind, type, owner, area, id or name |
| `create_region` / `update_region` / `delete_region` | Rect, circle or polygon regions; renaming updates triggers |
| `list_regions` | Regions and cameras |
| `create_camera` / `delete_camera` | Camera objects |
| `search_trigger_functions` | Find exact function names, parameter IDs, types, defaults and presets |
| `create_trigger` / `update_trigger` / `delete_trigger` | Create, fully replace or delete a trigger |
| `extend_trigger` | Append events, conditions, locals or actions while keeping the existing trigger |
| `set_trigger_enabled` | Turn a trigger on or off (enabled, initially on) |
| `list_triggers` / `get_trigger` | Trigger outline, variables; one trigger with its Galaxy |
| `get_galaxy_script` | Preserved SC2 script when available, otherwise generated Galaxy, or a single Strata trigger section |
| `create_variable` / `delete_variable` | Global trigger variables |
| `set_custom_script` | Custom Galaxy code |
| `set_string` / `get_strings` / `delete_string` | Localized text |
| `set_data_field` / `list_data` | GameData catalog fields (e.g. CUnit Marine LifeMax) |
| `delete_data` / `delete_data_field` | Remove a map data entry (refused while referenced unless `force`) or one field |
| `list_base_units` | Real StarCraft II units (id, name, race, size) from your install |
| `search_base_data` / `get_base_data` | Base-game catalogs: find ids, read inherited fields (Marine LifeMax 45) |
| `set_map_info` / `set_player` | Map properties and player slots. A start coordinate reuses or creates a StartLoc point. Passing null removes the assignment and keeps the point |
| `validate_map` | Problems list, including the data reference audit and start-location connectivity |
| `test_in_game` | Start StarCraft II on the current map, like the editor's Test Document |
| `undo` / `redo` / `history` | History on the active target |

The base-game tools read your own StarCraft II install (`STRATA_SC2_DIR`, or
the default Program Files folder): on start the server indexes Core, Liberty,
Swarm, Void and the multiplayer mods in the background and caches the index
next to the token file. `editor_status` reports `base_data`. No Blizzard data
ships with Strata.

Tool failures (bad arguments, out-of-range values, missing names) come back
as tool results with `isError: true` and a message that says what was wrong
and what is valid. Unknown argument names are rejected, which catches typos.

### Start a playable melee map

After checking `editor_status` and saving your current map, call `map_new`
with `{"width":96,"height":96,"tileset":"Agria","melee_bases":true}`.
Each player gets an assigned start, eight mineral fields and two geysers.
Check the two `players[].start_location` values in `map_summary` and use
`validate_map` before `test_in_game`. The preset needs at least 48 × 48
cells. By default MCP leaves the map empty for manual placement. Without
start locations the standard melee trigger can end the game immediately.

### Build and check a custom map

1. Check `editor_status` and `map_summary` before editing. When `trigger_source`
   is `sc2_editor`, the original script is preserved. Strata cannot merge new
   triggers into that archive. A `.strata.json` project can hold work in progress.
2. For a new map call `map_new` with
   `{"width":32,"height":32,"tileset":"Agria","base_level":3,"melee":false}`.
   This replaces the current document. Save any work first.
3. Call `search_trigger_functions` with
   `{"query":"UnitCreate","kind":"action","limit":1}`. Use the returned
   parameter IDs in an `args` object. Omitted parameters use library defaults.
   Missing required values and misspelled keys produce an error.
4. Pass [wave.json](examples/wave.json) as the arguments to `preview_edits`.
   It flattens and paints an area, places two player starts and a named point,
   then builds a recurring wave. Inspect the results and validation messages. Preview
   works with live edits disabled and leaves the map and history untouched.
5. Send the same `steps` to `apply_edits`, optionally adding
   `"label":"Spawn wave"` beside `steps`. The server reruns the edits on the
   current map. Preview again if the map has changed. A failing step rolls
   back the whole group. Validation messages are advisory.
6. Inspect `get_trigger` with `{"name":"Wave"}`, `sample_height` with
   `{"points":[[14,14],[19,19]]}`, then `render_map` and `validate_map`.
   Use `check_path` for routes. Save with `map_save` or use `undo` to discard
   the entire group.

Each step has a `tool` name and an `arguments` object. Steps run in order
and can refer to names created earlier. Step indexes start at zero. Only
undoable map edits are accepted. Keep file operations, game launches,
queries, history actions and other batches outside the group.

For an exact terrain fill, use `{"tool":"flatten","rect":[10,10,18,18],"height":17}`
as the arguments to `terrain_brush`. The two integer corners include all
boundary vertices and enclose 8 × 8 pathing cells. A fill defaults to full
strength. Omit radius, shape, falloff, passes and stroke coordinates.
Texture layer indices start at zero in `map_summary.terrain.texture_layers`.
Use `map_summary.terrain.suggested_textures` to choose another texture for
the current tileset. The editor and MCP share 24 built-in palettes. You can
also supply a custom texture ID.

### Simplified trigger JSON

With a point named `Spawn`, pass this to `create_trigger`.

```json
{
  "name": "Spawn wave",
  "events": [{"function": "TriggerAddEventTimePeriodic", "args": {"dur": 30}}],
  "locals": [{"name": "Count", "type": "int", "initial": 3}],
  "actions": [
    {"function": "UnitCreate", "args": {
      "count": {"var": "Count"}, "type": {"string": "Marine"}, "pos": {"point": "Spawn"}
    }}
  ]
}
```

Use `extend_trigger` to append to existing sections. `update_trigger` replaces
the whole trigger and accepts the model JSON from `get_trigger`. A positional
`args` array also works for functions outside the searchable library. Leave
the trigger handle out of event arguments.

Plain strings are parsed as Galaxy expressions. Use `{"string":"Marine"}`
for literal text and `{"text":"Intro/Message"}` for a localized key.
Other expression forms include `var` (with an optional `index`), `preset`,
`point`, `raw`, nested calls, binary operators and `not`. Actions include
calls, assignments, branches, loops, waits, comments and raw Galaxy.
Use `"return"`, `"break"` and `"continue"` for control flow.

## Security model

- Both listeners bind loopback addresses only and refuse non-loopback peers.
- The live link requires the session token in the editor's first message;
  a wrong token gets a rejection and the socket closes. Tokens are compared
  in constant time. The token file is written with user-only permissions
  on Unix.
- Browser `Origin` headers are checked on the WebSocket handshake and on
  HTTP: allowed are no origin (native clients), `localhost`, `127.0.0.1` and
  `[::1]` on any port, and origins given with `--allow-origin`. Others get
  403. HTTP also checks `Host` against DNS rebinding.
- "Allow AI edits" in the editor is enforced by the editor, so it holds even
  if the server misbehaves.
- `map_open` and `map_save` touch the local disk on behalf of the MCP client
  you configured, like any local tool; `map_save` only writes `.SC2Map`,
  `.strata.json` or into an existing map folder. Replacing a map with unsaved
  changes needs `discard_changes: true`.

## How the live link works

The editor is the WebSocket client; messages are JSON text frames defined in
`strata_core::ops::link`:

1. editor → server `hello {token, protocol, client, version, allow_edits, map_name}`
2. server → editor `welcome {server, version, protocol}` or `rejected {reason}`
3. server → editor `request {id, tool, kind}` where `kind` is an `op`
   (`strata_core::ops::Op`), a `query` (`strata_core::ops::query::Query`),
   `undo`, `redo`, `status`, `load` or `saved`
4. editor → server `response {id, ok, result | error}`
5. editor → server `status {allow_edits, map_name}` when either changes

Ops and queries run through the same code headless and live
(`Op::run`, `Query::run`), so answers match. A newer editor connection
replaces an older one.

## Development

```sh
cargo test -p strata-mcp      # protocol, tools, HTTP, and live-link end-to-end tests
cargo test -p strata-core ops # op validation and undo, queries, link messages
```

Saving and loading `.SC2Map` goes through `strata-format`; `.strata.json`
(serde JSON of `MapDocument`) always works and is lossless.
