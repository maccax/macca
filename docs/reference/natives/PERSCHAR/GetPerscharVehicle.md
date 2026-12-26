---
name: GetPerscharVehicle
kind: native
category: PERSCHAR
status: experimental
confidence: verified
---

# GetPerscharVehicle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the vehicle linked to a persistent character, or an empty reference.

```lua
GetPerscharVehicle(perschar: Entity): Entity
```

## Parameters

- `perschar` (Entity): Live persistent character handle.

## Returns

Returns the vehicle linked to a persistent character, or an empty reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetPerscharVehicle(perschar)
```
