---
name: DatabindingRegisterObjectField
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingRegisterObjectField

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers the field at the supplied address against a script object and a field code after checking its position in the owning type.

```lua
DatabindingRegisterObjectField(fieldCode: Hash, scriptObject: int64, fieldAddress: int64): void
```

## Parameters

- `fieldCode` (Hash): Key identifying the script field.
- `scriptObject` (int64): Live object reference supplied by the script VM.
- `fieldAddress` (int64): Address of a live field belonging to the owning managed object.

## Returns

No return value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
