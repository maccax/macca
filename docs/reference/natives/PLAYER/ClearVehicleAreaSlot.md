---
name: ClearVehicleAreaSlot
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# ClearVehicleAreaSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears one area slot and deletes any entity still assigned to it.

```lua
ClearVehicleAreaSlot(areaSlot: integer, areaGroup: integer, areaPoint: integer): void
```

## Parameters

- `areaSlot` (integer): Zero-based zone index below the loaded zone count.
- `areaGroup` (integer): Zero-based group index in the zone.
- `areaPoint` (integer): Point index within the group. Use a nonnegative index below the point count.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearVehicleAreaSlot(areaSlot, areaGroup, areaPoint)
```
