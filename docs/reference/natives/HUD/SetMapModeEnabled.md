---
name: SetMapModeEnabled
kind: native
category: HUD
status: experimental
confidence: strong
---

# SetMapModeEnabled

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- modeHash: map mode key, 1762596571 observed with an area
SetMapModeEnabled(modeHash, true)
```
