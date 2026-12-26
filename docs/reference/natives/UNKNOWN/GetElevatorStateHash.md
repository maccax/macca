---
name: GetElevatorStateHash
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetElevatorStateHash

Returns the elevator state hash or the hash of Invalid if the record is missing.

```lua
GetElevatorStateHash(elevator: Hash): Hash
```

## Parameters

- `elevator` (Hash): World elevator key.

## Returns

The elevator state hash, or the hash of Invalid if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetElevatorStateHash(elevator))
```
