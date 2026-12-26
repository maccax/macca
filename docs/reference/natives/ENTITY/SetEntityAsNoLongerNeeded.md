---
name: SetEntityAsNoLongerNeeded
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# SetEntityAsNoLongerNeeded

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Releases the script's claim on the supplied entity.

```lua
SetEntityAsNoLongerNeeded(entityRef: Entity): void
```

## Parameters

- `entityRef` (Entity): Storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Client only.
