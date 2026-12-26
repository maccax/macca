---
name: SetVehicleAreaEnabled
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetVehicleAreaEnabled

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Enables or disables a registered vehicle area.

```lua
SetVehicleAreaEnabled(areaIndex: integer, enabled: boolean): void
```

## Parameters

- `areaIndex` (integer): Index of an existing vehicle area.
- `enabled` (boolean): True to enable, false to disable.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- areaIndex: index of an existing vehicle area
SetVehicleAreaEnabled(areaIndex, true)
```
