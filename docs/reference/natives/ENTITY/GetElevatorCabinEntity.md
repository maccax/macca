---
name: GetElevatorCabinEntity
kind: native
category: ENTITY
status: experimental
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

Returns the entity associated with the elevator cabin or an empty reference if unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- elevator: world elevator key
print(GetElevatorCabinEntity(elevator))
```
