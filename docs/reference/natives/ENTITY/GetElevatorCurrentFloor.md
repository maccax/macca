---
name: GetElevatorCurrentFloor
kind: native
category: ENTITY
status: stable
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

The integer part of the elevator's floor position, or 4294967295 if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetElevatorCurrentFloor(elevator))
```
