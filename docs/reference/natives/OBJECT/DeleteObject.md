---
name: DeleteObject
kind: native
category: OBJECT
status: experimental
confidence: guess
---

# DeleteObject

Deletes the object designated by the writable reference.

```lua
DeleteObject(objectRef: inout<Object>): void
```

## Parameters

- `objectRef` (inout<Object>): Writable storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Native contract only. Lua cannot supply the required storage.

## Example

```lua
-- DeleteObject requires writable native storage.
```

See also: SetObjectTintIndex
