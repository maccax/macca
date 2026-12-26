---
name: DatabindingCreateKey
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingCreateKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a managed value carrying the supplied 32-bit code.

```lua
DatabindingCreateKey(fieldCode: uint32): int64
```

## Parameters

- `fieldCode` (uint32): Key identifying the script field.

## Returns

Managed reference supplied to the calling script.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
