---
name: SetObjectAsNoLongerNeeded
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# SetObjectAsNoLongerNeeded

Releases the script's claim on an object and can clear the supplied reference.

```lua
SetObjectAsNoLongerNeeded(objectRef: Entity): void
```

## Parameters

- `objectRef` (Entity): Storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Client only.

See also: UnpinMapEntity, DoesThreadOwnThisEntity
