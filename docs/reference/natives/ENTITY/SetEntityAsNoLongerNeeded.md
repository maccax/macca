---
name: SetEntityAsNoLongerNeeded
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# SetEntityAsNoLongerNeeded

Releases the script's claim on the supplied entity.

```lua
SetEntityAsNoLongerNeeded(entityRef: inout<Entity>): void
```

## Parameters

- `entityRef` (inout<Entity>): Writable storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Native contract only. Lua cannot supply the required storage.

## Example

```lua
-- SetEntityAsNoLongerNeeded requires writable native storage.
```
