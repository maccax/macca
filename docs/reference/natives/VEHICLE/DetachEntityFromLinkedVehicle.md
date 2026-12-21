---
name: DetachEntityFromLinkedVehicle
kind: native
category: VEHICLE
status: experimental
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

Returns true if a release request was sent to the linked vehicle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
DetachEntityFromLinkedVehicle(otherEntity)
```
