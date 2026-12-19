---
name: GetDoorEntityFromHash
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetDoorEntityFromHash

Returns the door entity if it exists in the world, otherwise a null reference.

```lua
GetDoorEntityFromHash(doorHash: Hash): Entity
```

## Parameters

- `doorHash` (Hash): Key of the door to look up.

## Returns

Associated world entity reference, or a null reference.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetDoorEntityFromHash(doorHash))
```
