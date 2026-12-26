---
name: QueuePlayerActionGroupProperty
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# QueuePlayerActionGroupProperty

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues an accepted key in the secondary group queue with its option disabled.

```lua
QueuePlayerActionGroupProperty(groupId: integer, actionCode: Hash): void
```

## Parameters

- `groupId` (integer): Action group ID.
- `actionCode` (Hash): Nonzero key associated with the action.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: action group ID
-- actionCode: nonzero key associated with the action
QueuePlayerActionGroupProperty(groupId, actionCode)
```
