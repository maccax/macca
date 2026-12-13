---
name: ExplodeVehicle
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# ExplodeVehicle

Requests an explosion of the specified vehicle.

```lua
ExplodeVehicle(vehicle: Vehicle, explosionOption: boolean, ownerEntity: Entity): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `explosionOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `ownerEntity` (Entity): Entity supplied for attribution. The attribution rules are unconfirmed.

## Returns

No return value.

## Notes

Client only. The switch selects how the game attributes the explosion. Attribution from a supplied entity involves the active script context.
