---
name: ExplodeVehicle
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ExplodeVehicle

Requests an explosion of the specified vehicle.

```lua
ExplodeVehicle(vehicle: Vehicle, useDefaultAttribution: boolean = true, ownerEntity: Entity): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `useDefaultAttribution` (boolean): When false, allows the supplied owner to be considered.
- `ownerEntity` (Entity): Entity supplied for attribution. The attribution rules are not confirmed yet.

## Returns

No return value.

## Notes

Client only. The switch selects how the game attributes the explosion. Attribution from a supplied entity involves the active script context. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ExplodeVehicle(GetVehiclePedIsUsing(PlayerPedId()))
```
