---
name: DetachEntityFromLinkedVehicle
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# DetachEntityFromLinkedVehicle

Returns true if a release request was sent to the linked vehicle.

```lua
DetachEntityFromLinkedVehicle(otherEntity: Entity): boolean
```

## Parameters

- `otherEntity` (Entity): Other entity in the link.

## Returns

True if a release request was sent to the linked vehicle.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DetachEntityFromLinkedVehicle(PlayerPedId()))
```
