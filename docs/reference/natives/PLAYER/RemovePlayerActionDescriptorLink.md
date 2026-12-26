---
name: RemovePlayerActionDescriptorLink
kind: native
category: PLAYER
status: stable
confidence: strong
---

# RemovePlayerActionDescriptorLink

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePlayerActionDescriptorLink(0, 0)
```
