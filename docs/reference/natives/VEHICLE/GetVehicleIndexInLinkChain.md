---
name: GetVehicleIndexInLinkChain
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleIndexInLinkChain

Returns the vehicle index along the chain. The first link is zero. Returns -1 if absent.

```lua
GetVehicleIndexInLinkChain(vehicle: Vehicle, targetVehicle: Vehicle, maxLinks: integer): integer
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `targetVehicle` (Vehicle): Vehicle to locate in the chain.
- `maxLinks` (integer): Maximum links to follow. Nonpositive values effectively remove the limit.

## Returns

The vehicle's zero-based index in the chain, or -1 if absent.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleIndexInLinkChain(GetVehiclePedIsUsing(PlayerPedId()), GetVehiclePedIsUsing(PlayerPedId()), 0))
```
