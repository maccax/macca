---
name: SetPlayerActionProgress
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SetPlayerActionProgress

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets the progress shown for a supported player action.

```lua
SetPlayerActionProgress(actionId: integer, progress: number): void
```

## Parameters

- `actionId` (integer): Player action ID in the current context.
- `progress` (number): Progress fraction from 0 to 1.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- actionId: player action ID in the current context
SetPlayerActionProgress(actionId, 1.0)
```
