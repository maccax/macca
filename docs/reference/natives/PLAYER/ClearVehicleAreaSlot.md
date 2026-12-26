---
name: ClearVehicleAreaSlot
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ClearVehicleAreaSlot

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearVehicleAreaSlot(0, 0, 0)
```
