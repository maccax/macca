---
name: RegisterEntityLinkWithKey
kind: native
category: SCENARIO
status: experimental
confidence: strong
---

# RegisterEntityLinkWithKey

Registers a link from an entity identifier and an additional key, then returns the computed key.

```lua
RegisterEntityLinkWithKey(identifier: bytes[16], key: int64): int64
```

## Parameters

- `identifier` (bytes[16]): Sixteen-byte entity identifier supplied by address.
- `key` (int64): Additional link key.

## Returns

A value of type int64.

## Notes

Client only.
