---
name: DeleteCarriable
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# DeleteCarriable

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
