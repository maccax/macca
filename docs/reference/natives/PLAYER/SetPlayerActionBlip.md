---
name: SetPlayerActionBlip
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetPlayerActionBlip

Associates an existing map blip with a player action.

```lua
SetPlayerActionBlip(actionId: integer, blip: integer): void
```

## Parameters

- `actionId` (integer): Player action ID in the current context.
- `blip` (integer): Existing blip ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPlayerActionBlip(0, 0)
```
