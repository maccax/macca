---
name: IsVehicleLinkedToVehicle
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleLinkedToVehicle

Checks whether the second vehicle is linked to the first as a load.

```lua
IsVehicleLinkedToVehicle(carrier: Entity, load: Entity): boolean
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.
- `load` (Entity): Vehicle to carry.

## Returns

Checks whether the second vehicle is linked to the first as a load.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function isLoaded(carrier, car)
    return IsVehicleLinkedToVehicle(carrier, car)
end
```
