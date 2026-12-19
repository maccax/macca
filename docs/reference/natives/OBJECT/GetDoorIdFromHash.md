---
name: GetDoorIdFromHash
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# GetDoorIdFromHash

Resolves a door key to the ID used to check its state.

```lua
GetDoorIdFromHash(doorHash: Hash): int64
```

## Parameters

- `doorHash` (Hash): Key of the door to look up in the registry.

## Returns

64-bit property, or zero if the door record is absent.

## Notes

Experimental client call.
