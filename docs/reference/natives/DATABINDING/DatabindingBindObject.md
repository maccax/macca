---
name: DatabindingBindObject
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingBindObject

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resolves a nonzero binding code and the object's descriptor through the field manager.

```lua
DatabindingBindObject(fieldCode: uint32, scriptObject: int64): void
```

## Parameters

- `fieldCode` (uint32): Key identifying the script field.
- `scriptObject` (int64): Live object reference supplied by the script VM.

## Returns

No return value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
