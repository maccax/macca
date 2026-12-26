---
name: GetRandomVehicleSelectionKey
kind: native
category: PED
status: stable
confidence: strong
---

# GetRandomVehicleSelectionKey

Picks a random key from a selection built for the vehicle. Returns zero if the vehicle or candidates are missing.

```lua
GetRandomVehicleSelectionKey(vehicleLive: Vehicle): Hash
```

## Parameters

- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

A random key from the vehicle's selection, or 0 if the vehicle or candidates are missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRandomVehicleSelectionKey(GetVehiclePedIsUsing(PlayerPedId())))
```
