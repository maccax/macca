---
name: ReleaseEntityLinkWithKey
kind: native
category: SCENARIO
status: experimental
confidence: strong
---

# ReleaseEntityLinkWithKey

Releases one reference to the link selected by the entity identifier and extra key.

```lua
ReleaseEntityLinkWithKey(identifier: bytes[16], key: int64): void
```

## Parameters

- `identifier` (bytes[16]): Sixteen-byte entity identifier supplied by address.
- `key` (int64): Additional link key.

## Returns

No return value.

## Notes

Client only.
