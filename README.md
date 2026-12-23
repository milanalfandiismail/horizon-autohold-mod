# Auto Hold

Current version: **0.3.0** (WASM client mod).

Client-side Horizon mod (WASM) with three modes: **OFF**, **LEFT** click hold, and timed **RIGHT** use-click spam.

## Controls

Default key: **G** — rebind in Options → Controls → Key Binds (under Auto Hold).

| Current mode | Input | Result |
| --- | --- | --- |
| OFF | Single press | Enters LEFT after 300 ms |
| OFF | Double press within 300 ms | Enters RIGHT immediately and clicks |
| LEFT | Single press | Turns OFF immediately and releases attack |
| RIGHT | Single press | Turns OFF immediately |
| LEFT or RIGHT | Double press within 300 ms | Switches to the other mode |

A double press from OFF enters RIGHT; double press from LEFT switches to RIGHT; double press from RIGHT switches to LEFT.

## HUD

Small top-left indicator:

- `Auto Hold: OFF`
- `Auto Hold: LEFT`
- `Auto Hold: RIGHT 500ms`

RIGHT mode sends `key.use` once immediately and then once per interval.

## Settings

Options → Mods → Auto Hold → **Right Click Interval (ms)**:

- Range: 100–2000 ms
- Step: 50 ms
- Default: 500 ms

Changes apply live on the next tick; the HUD shows the current interval. The setting persists across restarts.

## Behavior

- **LEFT:** holds `key.attack` and sends one click, so breaking/attacking starts immediately.
- **RIGHT:** clicks `key.use` on the configured interval while active.
- **Disable:** releases only the mod's hold; a physically held mouse button keeps working normally.
- **Screens:** opening an inventory/chat/menu pauses actions; closing it resumes the active mode if still ON.
- If you use vanilla **Toggle Attack**, turn it off for predictable behavior.

## Build

Requires `cargo-horizon-mod` from the matching Horizon SDK (`c666da0ce8ba97d5542e9d321d40f9df10455e29`).

```sh
cargo test --offline
cargo horizon-mod build --wasm
```

Output: `target/horizon-mod/auto_hold.hmod` (a client-side WASM package).

## Install

1. Copy `auto_hold.hmod` into the game folder's `horizon-mods/` directory.
2. Add `mod.auto_hold:true` to `horizon-mods.txt` in the game folder.
3. Restart the client. The **Auto Hold** section appears under Options → Controls → Key Binds.
