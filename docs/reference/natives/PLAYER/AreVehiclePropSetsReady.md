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

Client only. Tried in the game on 24/12/2026: still false after ten seconds for five loads out of six that were there to see. Do not wait for it.

## Example

```lua
print(AreVehiclePropSetsReady(GetVehiclePedIsUsing(PlayerPedId())))
```
