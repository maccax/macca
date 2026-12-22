---
name: ClearVehicleArea
kind: native
category: PLAYER
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
ClearVehicleArea(areaSlot)
```
