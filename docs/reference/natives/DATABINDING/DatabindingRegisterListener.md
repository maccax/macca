---
name: DatabindingRegisterListener
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingRegisterListener

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Associates a managed value with an interface notification key.

```lua
DatabindingRegisterListener(bindingCode: uint32, bindingValue: int64): void
```

## Parameters

- `bindingCode` (uint32): Interface binding key.
- `bindingValue` (int64): Managed reference to the bound value.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingCode: interface binding key
-- bindingValue: managed reference to the bound value
DatabindingRegisterListener(bindingCode, bindingValue)
```
