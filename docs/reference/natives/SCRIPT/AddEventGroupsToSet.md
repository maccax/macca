---
name: AddEventGroupsToSet
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# AddEventGroupsToSet

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds event groups to a set. A nonzero key returns true even if nothing was added.

```lua
AddEventGroupsToSet(setKey: uint32, groupIds: bytes[16]): boolean
```

## Parameters

- `setKey` (uint32): Nonzero group set key.
- `groupIds` (bytes[16]): Managed 16-byte descriptor holding a reference and the number of 32-bit identifiers.

## Returns

Adds event groups to a set. A nonzero key returns true even if nothing was added.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- setKey: nonzero group set key
-- groupIds: managed 16-byte descriptor holding a reference and the number of 32-bit identifiers
print(AddEventGroupsToSet(setKey, groupIds))
```
