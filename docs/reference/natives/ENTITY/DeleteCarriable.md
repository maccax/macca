---
name: DeleteCarriable
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# DeleteCarriable

Deletes a carriable entity through its writable reference.

```lua
DeleteCarriable(carriableRef: inout<Entity>): void
```

## Parameters

- `carriableRef` (inout<Entity>): Writable storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Native contract only. Lua cannot supply the required storage.

## Example

```lua
-- DeleteCarriable requires writable native storage.
```

See also: SetEntityCompletelyDisableCollision, IsEntityAttached, SetEntityAsMissionEntity
