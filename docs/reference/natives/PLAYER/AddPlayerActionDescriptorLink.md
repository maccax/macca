---
name: AddPlayerActionDescriptorLink
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# AddPlayerActionDescriptorLink

Adds a prepared reference to a separate list on the player action.

```lua
AddPlayerActionDescriptorLink(actionId: integer, actionLink: int64): void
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
AddPlayerActionDescriptorLink(actionId, actionLink)
```
