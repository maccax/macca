---
name: GetPlayerActionByGroupAndHash
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetPlayerActionByGroupAndHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds an action ID by its key within a group. Returns zero if missing.

```lua
GetPlayerActionByGroupAndHash(groupId: integer, actionHash: Hash): integer
```

## Parameters

- `groupId` (integer): Action group ID.
- `actionHash` (Hash): Key of the action in this group.

## Returns

Finds an action ID by its key within a group. Returns zero if missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: action group ID
-- actionHash: key of the action in this group
print(GetPlayerActionByGroupAndHash(groupId, actionHash))
```
