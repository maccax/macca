---
name: SetObjectAsNoLongerNeeded
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# SetObjectAsNoLongerNeeded

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
