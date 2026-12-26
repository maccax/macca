---
name: ReleaseEntityReference
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# ReleaseEntityReference

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a two-word handle for release and clears both words in the caller's storage.

```lua
ReleaseEntityReference(entity: Entity): void
```

## Parameters

- `entity` (Entity): Writable sixteen-byte entity reference, cleared in full.

## Returns

No return value.

## Notes

Experimental client call.
