---
name: SetPlayerActionText
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerActionText

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Passes managed text to the player action.

```lua
SetPlayerActionText(actionId: integer, actionText: int64): void
```

## Parameters

- `actionId` (integer): Player action ID in the current context.
- `actionText` (int64): Valid managed text object created for the label.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- actionId: player action ID in the current context
-- actionText: valid managed text object created for the label
SetPlayerActionText(actionId, actionText)
```
