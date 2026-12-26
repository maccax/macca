---
name: CreatePlayerActionFromPackedData
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# CreatePlayerActionFromPackedData

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a player action from packed descriptors and returns its action identifier.

```lua
CreatePlayerActionFromPackedData(data: bytes[160], context: int64, variant: integer): integer
```

## Parameters

- `data` (bytes[160]): Inline data containing the action target, settings and attachments.
- `context` (int64): Eight-byte context attached to the request.
- `variant` (integer): Variant selection passed to the constructor.

## Returns

A value of type integer.

See also: PlayerPedId
