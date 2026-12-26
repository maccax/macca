---
name: DatabindingClearIndexedHandler
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingClearIndexedHandler

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests removal of the value assigned to a binding index.

```lua
DatabindingClearIndexedHandler(bindingCode: integer, slotIndex: uint32): void
```

## Parameters

- `bindingCode` (integer): Interface binding key.
- `slotIndex` (uint32): Binding index from 0 to 9.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- bindingCode: interface binding key
-- slotIndex: binding index from 0 to 9
DatabindingClearIndexedHandler(bindingCode, slotIndex)
```
