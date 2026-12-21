---
name: IsVehicleInCarrierSlot
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleInCarrierSlot

Checks whether the vehicle is assigned to a carrier slot.

```lua
IsVehicleInCarrierSlot(load: Entity): boolean
```

## Parameters

- `load` (Entity): Vehicle to carry.

## Returns

Checks whether the vehicle is assigned to a carrier slot.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleInCarrierSlot(PlayerPedId()))
```
