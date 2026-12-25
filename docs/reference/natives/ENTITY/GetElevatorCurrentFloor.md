---
name: GetElevatorCurrentFloor
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetElevatorCurrentFloor

Reads the integer part of the elevator's floor position. A missing record returns 4294967295.

```lua
GetElevatorCurrentFloor(elevator: Hash): uint32
```

## Parameters

- `elevator` (Hash): World elevator key.

## Returns

Reads the integer part of the elevator's floor position. A missing record returns 4294967295.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- elevator: world elevator key
print(GetElevatorCurrentFloor(elevator))
```
