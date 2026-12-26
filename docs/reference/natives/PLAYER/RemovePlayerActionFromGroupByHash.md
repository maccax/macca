---
name: RemovePlayerActionFromGroupByHash
kind: native
category: PLAYER
status: stable
confidence: strong
---

# RemovePlayerActionFromGroupByHash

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePlayerActionFromGroupByHash(0, actionHash)
```
