---
name: RemoveEventGroupsFromSet
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# RemoveEventGroupsFromSet

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes the specified event groups from a set. Always returns zero.

```lua
RemoveEventGroupsFromSet(setKey: uint32, groupIds: bytes[16]): int64
```

## Parameters

- `setKey` (uint32): Nonzero group set key.
- `groupIds` (bytes[16]): Managed 16-byte descriptor holding a reference and the number of 32-bit identifiers.

## Returns

Removes the specified event groups from a set. Always returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- setKey: nonzero group set key
-- groupIds: managed 16-byte descriptor holding a reference and the number of 32-bit identifiers
print(RemoveEventGroupsFromSet(setKey, groupIds))
```
