---
name: ClearVehicleAreaGroup
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# ClearVehicleAreaGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears slots in a single group of the vehicle area.

```lua
ClearVehicleAreaGroup(areaSlot: integer, areaGroup: integer): void
```

## Parameters

- `areaSlot` (integer): Zero-based zone index below the loaded zone count.
- `areaGroup` (integer): Zero-based group index in the zone.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearVehicleAreaGroup(areaSlot, areaGroup)
```
