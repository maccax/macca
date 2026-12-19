---
name: GetDoorEntityFromHash
kind: native
category: ENTITY
status: experimental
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

Experimental client call.
