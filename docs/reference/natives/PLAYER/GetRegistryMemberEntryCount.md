---
name: GetRegistryMemberEntryCount
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetRegistryMemberEntryCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Counts entries attached to an existing member of a group.

```lua
GetRegistryMemberEntryCount(groupKey: integer, memberKey: integer): integer
```

## Parameters

- `groupKey` (integer): Group key in the second loaded registry.
- `memberKey` (integer): Key of an existing group member.

## Returns

Counts entries attached to an existing member of a group.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetRegistryMemberEntryCount(groupKey, memberKey)
```
