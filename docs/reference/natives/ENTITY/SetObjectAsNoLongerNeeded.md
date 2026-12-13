---
name: SetObjectAsNoLongerNeeded
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# SetObjectAsNoLongerNeeded

Releases the script's claim on an object and can clear the supplied reference.

```lua
SetObjectAsNoLongerNeeded(objectRef: inout<Object>): void
```

## Parameters

- `objectRef` (inout<Object>): Writable storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Native contract only. Lua cannot supply the required storage.

## Example

```lua
-- SetObjectAsNoLongerNeeded requires writable native storage.
```

See also: UnpinMapEntity, DoesThreadOwnThisEntity
