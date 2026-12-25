---
name: GetElevatorStateHash
kind: native
category: UNKNOWN
status: experimental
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

Returns the elevator state hash or the hash of Invalid if the record is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- elevator: world elevator key
print(GetElevatorStateHash(elevator))
```
