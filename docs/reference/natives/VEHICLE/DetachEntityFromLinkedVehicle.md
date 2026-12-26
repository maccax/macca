---
name: DetachEntityFromLinkedVehicle
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# DetachEntityFromLinkedVehicle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
