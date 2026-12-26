---
name: ClearVehicleArea
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ClearVehicleArea

Clears the slots in all groups of a vehicle area.

```lua
ClearVehicleArea(areaSlot: integer): void
```

## Parameters

- `areaSlot` (integer): Zero-based zone index below the loaded zone count.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearVehicleArea(0)
```
