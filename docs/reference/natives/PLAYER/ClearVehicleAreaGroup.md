---
name: ClearVehicleAreaGroup
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ClearVehicleAreaGroup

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearVehicleAreaGroup(0, 0)
```
