---
name: GetPerscharVehicle
kind: native
category: PERSCHAR
status: experimental
confidence: verified
---

# GetPerscharVehicle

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
