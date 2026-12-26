---
name: RemovePlayerActionListValue
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# RemovePlayerActionListValue

Removes the first matching eight-byte value from the list for a player action.

```lua
RemovePlayerActionListValue(actionId: uint32, value: int64): void
```

## Parameters

- `actionId` (uint32): ID of an existing player action.
- `value` (int64): Eight-byte input. Its encoding is not known yet.

## Returns

No return value.
