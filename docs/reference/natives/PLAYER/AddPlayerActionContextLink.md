---
name: AddPlayerActionContextLink
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# AddPlayerActionContextLink

Adds a context link to the action if it has fewer than sixteen entries.

```lua
AddPlayerActionContextLink(actionId: integer, actionLink: int64): void
```

## Parameters

- `actionId` (integer): Player action ID in the current context.
- `actionLink` (int64): Eight-byte managed value associated with the action.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- actionId: player action ID in the current context
-- actionLink: eight-byte managed value associated with the action
AddPlayerActionContextLink(actionId, actionLink)
```
