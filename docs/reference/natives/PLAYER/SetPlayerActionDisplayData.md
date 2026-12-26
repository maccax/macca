---
name: SetPlayerActionDisplayData
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SetPlayerActionDisplayData

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies display settings and a managed label to an existing player action.

```lua
SetPlayerActionDisplayData(actionId: integer, displayData: bytes[24]): void
```

## Parameters

- `actionId` (integer): Player action ID in the current context.
- `displayData` (bytes[24]): Display record with a compatible label reference.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- actionId: player action ID in the current context
-- displayData: display record with a compatible label reference
SetPlayerActionDisplayData(actionId, displayData)
```
