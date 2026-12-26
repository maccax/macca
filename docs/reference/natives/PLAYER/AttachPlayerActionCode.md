---
name: AttachPlayerActionCode
kind: native
category: PLAYER
status: stable
confidence: strong
---

# AttachPlayerActionCode

Attaches a nonzero code to a player action through the command queue.

```lua
AttachPlayerActionCode(actionId: integer, actionCode: Hash): void
```

## Parameters

- `actionId` (integer): Player action ID.
- `actionCode` (Hash): Key of the action associated with the target.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AttachPlayerActionCode(0, actionCode)
```
