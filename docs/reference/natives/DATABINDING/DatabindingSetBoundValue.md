---
name: DatabindingSetBoundValue
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingSetBoundValue

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a code and a managed value to the binding service in mode 2. The service can process the request immediately or queue it.

```lua
DatabindingSetBoundValue(bindingCode: uint32, bindingValue: int64): void
```

## Parameters

- `bindingCode` (uint32): Lookup key in the script binding service.
- `bindingValue` (int64): Managed value associated with the binding key.

## Returns

No return value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
