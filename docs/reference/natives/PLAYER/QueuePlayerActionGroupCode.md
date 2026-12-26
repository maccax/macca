---
name: QueuePlayerActionGroupCode
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# QueuePlayerActionGroupCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues a validated key for the action group in normal mode.

```lua
QueuePlayerActionGroupCode(groupId: integer, actionHash: Hash): void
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
QueuePlayerActionGroupCode(groupId, actionHash)
```
