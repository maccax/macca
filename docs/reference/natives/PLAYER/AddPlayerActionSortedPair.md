---
name: AddPlayerActionSortedPair
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# AddPlayerActionSortedPair

Adds an integer pair to a player action and sorts the pairs by their first integer.

```lua
AddPlayerActionSortedPair(actionId: integer, commandValue: integer, otherValue: integer): void
```

## Parameters

- `actionId` (integer): Player action ID.
- `commandValue` (integer): Integer passed to the command.
- `otherValue` (integer): Second integer passed to the command.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddPlayerActionSortedPair(actionId, commandValue, otherValue)
```
