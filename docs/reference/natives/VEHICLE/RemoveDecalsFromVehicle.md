---
name: RemoveDecalsFromVehicle
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RemoveDecalsFromVehicle

Removes decals from the vehicle's surfaces.

```lua
RemoveDecalsFromVehicle(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveDecalsFromVehicle(GetVehiclePedIsUsing(PlayerPedId()))
```

See also: AddDecalWithParams, RequestScriptedDecalTextures
