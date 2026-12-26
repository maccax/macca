---
name: AttachPlayerActionContext
kind: native
category: PLAYER
status: stable
confidence: strong
---

# AttachPlayerActionContext

Updates a registration using a player-action identifier and a context value. The context format is not known yet.

```lua
AttachPlayerActionContext(actionId: integer, context: int64): void
```

## Parameters

- `actionId` (integer): Identifier of the action being processed. Signed 32-bit input. Which values are valid is not known yet.
- `context` (int64): Nonzero context reference to attach to the action.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- actionId and context come from the game; a context of 0 is refused.
AttachPlayerActionContext(actionId, context)
```
