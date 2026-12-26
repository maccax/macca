---
name: RemovePlayerActionFromGroupByHash
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# RemovePlayerActionFromGroupByHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests removal of a group action by its key.

```lua
RemovePlayerActionFromGroupByHash(groupId: integer, actionHash: Hash): void
```

## Parameters

- `groupId` (integer): Action group ID.
- `actionHash` (Hash): Key of the action in this group.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: action group ID
-- actionHash: key of the action in this group
RemovePlayerActionFromGroupByHash(groupId, actionHash)
```
