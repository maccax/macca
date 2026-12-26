---
name: AreVehiclePropSetsReady
kind: native
category: PLAYER
status: stable
confidence: strong
---

# AreVehiclePropSetsReady

Checks whether all requested vehicle prop sets are ready. May return true if there is nothing to wait for.

```lua
AreVehiclePropSetsReady(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Available vehicle or null handle.

## Returns

Checks whether all requested vehicle prop sets are ready. May return true if there is nothing to wait for.

## Notes

Client only. Tried in the game on 24 and 25/12/2026: true at the same time as the objects appear, for a load in slot 1, never for one in slot 2 (GetVehiclePropSet). Do not wait for it without a time limit.

## Example

```lua
print(AreVehiclePropSetsReady(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: AddPropSetForVehicle, GetVehiclePropSet
