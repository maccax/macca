---
name: GetPerscharVehicle
kind: native
category: PERSCHAR
status: stable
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

The persistent character's linked vehicle, or an empty reference.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- perschar: one of the persistent characters of the game
print(GetPerscharVehicle(perschar))
```
