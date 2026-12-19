---
name: RemovePlayerActionContextLink
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# RemovePlayerActionContextLink

Removes the first matching action link and fills the gap with the last entry.

```lua
RemovePlayerActionContextLink(actionId: integer, context: bytes[8]): void
```

## Parameters

- `actionId` (integer): Action holding the link.
- `context` (bytes[8]): Reference to the eight-byte context used to find the link.

## Returns

No return value.

## Notes

Client only.
