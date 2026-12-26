---
name: AddPlayerActionSortedPair
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPlayerActionSortedPair(0, 0, 0)
```
