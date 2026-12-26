---
name: SetPlayerActionBlip
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerActionBlip

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- actionId: player action ID in the current context
-- blip: existing blip ID
SetPlayerActionBlip(actionId, blip)
```
