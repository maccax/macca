---
name: DeleteObject
kind: native
category: OBJECT
status: experimental
confidence: verified
---

# DeleteObject

Requests object removal and clears the supplied reference.

```lua
DeleteObject(objectRef: Entity): void
```

## Parameters

- `objectRef` (Entity): Storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Client and server. On the server: the same as DeleteEntity.

See also: SetObjectTintIndex
