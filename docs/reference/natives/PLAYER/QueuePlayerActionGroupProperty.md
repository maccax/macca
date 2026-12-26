---
name: QueuePlayerActionGroupProperty
kind: native
category: PLAYER
status: stable
confidence: strong
---

# QueuePlayerActionGroupProperty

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueuePlayerActionGroupProperty(0, actionCode)
```
