---
name: SetMapModeEnabled
kind: native
category: HUD
status: stable
confidence: strong
---

# SetMapModeEnabled

Enables or removes a map mode by key. Another mode may retain priority.

```lua
SetMapModeEnabled(modeHash: Hash, enabled: boolean): void
```

## Parameters

- `modeHash` (Hash): Map mode key, 1762596571 observed with an area.
- `enabled` (boolean): True to enable, false to disable.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetMapModeEnabled(modeHash, true)
```
