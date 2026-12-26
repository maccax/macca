---
name: SetVehicleAreaGroupEnabled
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetVehicleAreaGroupEnabled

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleAreaGroupEnabled(0, 0, true)
```
