---
name: RegisterEntityLink
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# RegisterEntityLink

Registers a link for a reference and returns its long key.

```lua
RegisterEntityLink(identifier: bytes[16]): int64
```

## Parameters

- `identifier` (bytes[16]): Entity identifier supplied in sixteen bytes.

## Returns

64-bit result. Its meaning is not confirmed yet.

## Notes

Client only.
