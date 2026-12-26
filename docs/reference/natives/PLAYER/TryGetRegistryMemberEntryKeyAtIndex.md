---
name: TryGetRegistryMemberEntryKeyAtIndex
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetRegistryMemberEntryKeyAtIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the apparent key of an entry belonging to the specified member. Preserves the output on failure.

```lua
TryGetRegistryMemberEntryKeyAtIndex(groupKey: integer, memberKey: integer, entryIndex: integer): (boolean, integer)
```

## Parameters

- `groupKey` (integer): Group key in the second loaded registry.
- `memberKey` (integer): Key of an existing group member.
- `entryIndex` (integer): Zero-based index below the number of entries.

## Returns

- `result` (boolean): Reads the apparent key of an entry belonging to the specified member. Preserves the output on failure.
- `signedOut` (integer): Receives the 32-bit integer on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetRegistryMemberEntryKeyAtIndex(groupKey, memberKey, entryIndex)
```
