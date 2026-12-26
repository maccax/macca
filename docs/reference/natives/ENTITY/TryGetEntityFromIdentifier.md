---
name: TryGetEntityFromIdentifier
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# TryGetEntityFromIdentifier

Resolves a composite identifier and writes the entity reference. The boolean reports lookup success.

```lua
TryGetEntityFromIdentifier(identifier: bytes[16]): (boolean, Entity)
```

## Parameters

- `identifier` (bytes[16]): Sixteen-byte composite key to resolve.

## Returns

- `result` (boolean): True when the entity was found.
- `entityOut` (Entity): The entity.

## Notes

Experimental client call.
