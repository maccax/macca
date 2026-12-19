---
name: QueuePlayerActionCode
kind: native
category: PLAYER
status: stable
confidence: strong
---

# QueuePlayerActionCode

Queues a valid nonzero code for the player action in mode 0.

```lua
QueuePlayerActionCode(actionId: integer, actionCode: Hash): void
```

## Parameters

- `actionId` (integer): ID of an existing player action.
- `actionCode` (Hash): Nonzero code to validate and queue in mode 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueuePlayerActionCode(0, actionCode)
```

See also: QueuePlayerActionCodeAlternate
