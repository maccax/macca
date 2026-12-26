---
name: GetScriptObjectTransform
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetScriptObjectTransform

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up an object's position and rotation in a script context. Some entries provide only a heading or a zero rotation.

```lua
GetScriptObjectTransform(objectKey: Hash, contextId: uint32): (boolean, vector3, vector3)
```

## Parameters

- `objectKey` (Hash): Key of the marker or object to resolve.
- `contextId` (uint32): Lookup context, also obtained from the current thread.

## Returns

- `result` (boolean): Not described yet.
- `positionOut` (vector3): Not described yet.
- `rotationOut` (vector3): Not described yet.

## Notes

Experimental client call.
