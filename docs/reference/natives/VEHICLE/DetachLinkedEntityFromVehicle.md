---
name: DetachLinkedEntityFromVehicle
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# DetachLinkedEntityFromVehicle

Requests release only if this entity is linked to the specified vehicle.

```lua
DetachLinkedEntityFromVehicle(vehicle: Vehicle, otherEntity: Entity): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `otherEntity` (Entity): Other entity in the link.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DetachLinkedEntityFromVehicle(GetVehiclePedIsUsing(PlayerPedId()), PlayerPedId())
```
