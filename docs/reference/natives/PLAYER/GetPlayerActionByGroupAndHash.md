---
name: GetPlayerActionByGroupAndHash
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPlayerActionByGroupAndHash

Finds an action ID by its key within a group. Returns zero if missing.

```lua
GetPlayerActionByGroupAndHash(groupId: integer, actionHash: Hash): integer
```

## Parameters

- `groupId` (integer): Action group ID.
- `actionHash` (Hash): Key of the action in this group.

## Returns

The matching action ID in the group, or 0 if absent.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayerActionByGroupAndHash(0, actionHash))
```
