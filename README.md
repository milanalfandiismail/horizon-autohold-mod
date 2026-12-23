# Auto Hold

Current version: **0.2.0** (WASM client mod).

Client-side Horizon mod (WASM): press **G** (rebindable in Controls) to toggle a held left-click (`key.attack`). Press again to release.

- **Default key:** `G` — change it in Options → Controls → Key Binds (under Auto Hold).
- **HUD indicator:** small `Auto Hold: ON` / `Auto Hold: OFF` box in the top-left corner.
- **Enable:** holds `key.attack` and sends one click, so breaking/attacking starts immediately.
- **Disable:** releases only the mod's hold; a physically held mouse button keeps working normally.
- **Screens:** opening an inventory/chat/menu releases the hold; closing it reapplies auto-hold if still ON.

## Build

Requires `cargo-horizon-mod` from the matching Horizon SDK (`c666da0ce8ba97d5542e9d321d40f9df10455e29`).

```sh
cargo horizon-mod build --wasm
```

Output: `target/horizon-mod/auto_hold.hmod` (a client-side WASM package).

## Install

1. Copy `auto_hold.hmod` into the game folder's `horizon-mods/` directory.
2. Add `mod.auto_hold:true` to `horizon-mods.txt` in the game folder.
3. Restart the client. The **Auto Hold** section appears under Options → Controls → Key Binds.

## Notes

- If you use vanilla's **Toggle Attack** option, turn it off for predictable behavior.
- Doesn't touch inventory, right-click/use, or any server config.
