---
name: DatabindingSetIndexedHandler
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingSetIndexedHandler

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers a managed value at one of ten binding indices.

```lua
DatabindingSetIndexedHandler(bindingCode: uint32, slotIndex: uint32, bindingValue: int64): void
```

## Parameters

- `bindingCode` (uint32): Interface binding key.
- `slotIndex` (uint32): Binding index from 0 to 9.
- `bindingValue` (int64): Non-null managed value for this index.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingCode: interface binding key
-- slotIndex: binding index from 0 to 9
-- bindingValue: non-null managed value for this index
DatabindingSetIndexedHandler(bindingCode, slotIndex, bindingValue)
```
