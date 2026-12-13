---
name: DeleteEntityByReference
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# DeleteEntityByReference

Deletes the entity designated by a writable reference.

```lua
DeleteEntityByReference(entityRef: inout<Entity>): void
```

## Parameters

- `entityRef` (inout<Entity>): Writable storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Native contract only. Lua cannot supply the required storage.

## Example

```lua
-- DeleteEntityByReference requires writable native storage.
```

See also: SetEntityAsMissionEntity
