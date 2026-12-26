---
name: GetElevatorCabinEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetElevatorCabinEntity

Returns the entity associated with the elevator cabin or an empty reference if unavailable.

```lua
GetElevatorCabinEntity(elevator: Hash): Entity
```

## Parameters

- `elevator` (Hash): World elevator key.

## Returns

The elevator cabin's associated entity, or an empty reference if unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetElevatorCabinEntity(elevator))
```
