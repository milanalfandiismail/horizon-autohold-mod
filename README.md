# Auto Hold

Client-side native Horizon mod: press **G** (rebindable in Controls) to toggle a held left-click (`key.attack`). Press again to release.

- **Default key:** `G` — change it in Options → Controls → Key Binds (under Auto Hold).
- **HUD indicator:** small `Auto Hold: ON` / `Auto Hold: OFF` box in the top-left corner.
- **Enable:** holds `key.attack` and sends one click, so breaking/attacking starts immediately.
- **Disable:** releases only the mod's hold; a physically held mouse button keeps working normally.
- **Screens:** opening an inventory/chat/menu releases the hold; closing it reapplies auto-hold if still ON.

## Build

Requires the pinned Horizon native build (`nightly-2026-12-20-c666da0`, game `26.3`).

```sh
cargo horizon-mod build
```

Output: `target/horizon-mod/auto_hold.hmod`. Install it on a Horizon client build with the same pins (client native mod, not a server plugin).

## Notes

- If you use vanilla's **Toggle Attack** option, turn it off for predictable behavior.
- Doesn't touch inventory, right-click/use, or any server config.
