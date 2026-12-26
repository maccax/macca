---
name: TryGetRegistryGroupMemberKeyAtIndex
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetRegistryGroupMemberKeyAtIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a group member key in the second registry. Returns false without changing the output on failure.

```lua
TryGetRegistryGroupMemberKeyAtIndex(groupKey: integer, entryIndex: integer): (boolean, integer)
```

## Parameters

- `groupKey` (integer): Group key in the second loaded registry.
- `entryIndex` (integer): Zero-based index below the number of entries.

## Returns

- `result` (boolean): Reads a group member key in the second registry. Returns false without changing the output on failure.
- `memberOut` (integer): Receives the requested member key.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetRegistryGroupMemberKeyAtIndex(groupKey, entryIndex)
```
