---
name: DatabindingClearIndexedHandler
kind: native
category: DATABINDING
status: stable
confidence: strong
---

# DatabindingClearIndexedHandler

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DatabindingClearIndexedHandler(0, 0)
```
