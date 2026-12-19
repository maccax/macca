---
name: RemovePlayerActionMember
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# RemovePlayerActionMember

Removes a matching member from a player action. If the action or member cannot be found, the collection is left alone.

```lua
RemovePlayerActionMember(actionId: integer, memberId: int64): void
```

## Parameters

- `actionId` (integer): ID of an existing player action.
- `memberId` (int64): 64-bit identifier to remove from the action.

## Returns

No return value.
