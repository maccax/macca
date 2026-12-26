---
name: RequestPlayerActionRelease
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# RequestPlayerActionRelease

Requests release of a player action through a callback. The exact time at which the ID becomes invalid is not confirmed yet.

```lua
RequestPlayerActionRelease(actionId: integer): void
```

## Parameters

- `actionId` (integer): ID of the action being released.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestPlayerActionRelease(0)
```
