---
name: ReleaseEntityReference
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# ReleaseEntityReference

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
