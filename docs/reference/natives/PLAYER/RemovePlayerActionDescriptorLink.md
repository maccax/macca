---
name: RemovePlayerActionDescriptorLink
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# RemovePlayerActionDescriptorLink

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes a matching reference from a separate list on a player action.

```lua
RemovePlayerActionDescriptorLink(actionId: integer, actionLink: int64): void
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
RemovePlayerActionDescriptorLink(actionId, actionLink)
```
