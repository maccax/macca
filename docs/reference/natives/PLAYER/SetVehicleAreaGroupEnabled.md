---
name: SetVehicleAreaGroupEnabled
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetVehicleAreaGroupEnabled

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Enables or disables one group in a vehicle area.

```lua
SetVehicleAreaGroupEnabled(areaIndex: integer, areaGroup: integer, enabled: boolean): void
```

## Parameters

- `areaIndex` (integer): Index of an existing vehicle area.
- `areaGroup` (integer): Group index in the selected area.
- `enabled` (boolean): True to enable, false to disable.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- areaIndex: index of an existing vehicle area
-- areaGroup: group index in the selected area
SetVehicleAreaGroupEnabled(areaIndex, areaGroup, true)
```
