---
name: SetPerscharVehicle
kind: native
category: PERSCHAR
status: experimental
confidence: verified
---

# SetPerscharVehicle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Links a vehicle to the persistent character. An empty reference does not remove the link.

```lua
SetPerscharVehicle(perschar: Entity, vehicleLive: Vehicle): void
```

## Parameters

- `perschar` (Entity): Live persistent character handle.
- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPerscharVehicle(perschar, vehicleLive)
```
