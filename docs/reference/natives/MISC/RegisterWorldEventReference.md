---
name: RegisterWorldEventReference
kind: native
category: MISC
status: experimental
confidence: strong
---

# RegisterWorldEventReference

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resolves a 16-byte record reference and registers its identifier in a shared collection. The record type is not confirmed yet.

```lua
RegisterWorldEventReference(recordRef: bytes[16]): void
```

## Parameters

- `recordRef` (bytes[16]): Binary record reference supplied by its owning system.

## Returns

No return value.
