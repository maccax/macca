---
name: DeleteCarriable
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# DeleteCarriable

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Deletes a carriable entity through its writable reference.

```lua
DeleteCarriable(carriableRef: Entity): void
```

## Parameters

- `carriableRef` (Entity): Storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Client only.

See also: SetEntityCompletelyDisableCollision, IsEntityAttached, SetEntityAsMissionEntity
