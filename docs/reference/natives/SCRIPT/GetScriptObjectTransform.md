---
name: GetScriptObjectTransform
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetScriptObjectTransform

Looks up an object's position and rotation in a script context. Some entries provide only a heading or a zero rotation.

```lua
GetScriptObjectTransform(objectKey: Hash, contextId: uint32): (boolean, vector3, vector3)
```

## Parameters

- `objectKey` (Hash): Key of the marker or object to resolve.
- `contextId` (uint32): Lookup context, also obtained from the current thread.

## Returns

- `result` (boolean): result
- `positionOut` (vector3): positionOut
- `rotationOut` (vector3): rotationOut

## Notes

Experimental client call.
