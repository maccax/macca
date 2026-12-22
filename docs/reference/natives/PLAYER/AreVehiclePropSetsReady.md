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

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AreVehiclePropSetsReady(GetVehiclePedIsUsing(PlayerPedId())))
```
