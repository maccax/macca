---
name: QueuePlayerActionCodeAlternate
kind: native
category: PLAYER
status: stable
confidence: strong
---

# QueuePlayerActionCodeAlternate

Queues a validated code for the player action in mode 1.

```lua
QueuePlayerActionCodeAlternate(actionId: integer, actionCode: uint32): void
```

## Parameters

- `actionId` (integer): ID of an existing player action.
- `actionCode` (uint32): Code to validate and queue in mode 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueuePlayerActionCodeAlternate(0, 0)
```

See also: QueuePlayerActionCode
