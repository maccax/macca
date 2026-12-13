---
name: Unnamed_15379
kind: native
category: DATABINDING
status: experimental
confidence: guess
---

# Unnamed_15379

Sends a binding command for indices 0 to 9 and a nonzero managed value. Other inputs are ignored.

```lua
Unnamed_15379(bindingCode: uint32, slotIndex: uint32, bindingValue: managed value): void
```

## Parameters

- `bindingCode` (uint32): Lookup key in the script binding service.
- `slotIndex` (uint32): Destination slot, 0 through 9 inclusive. Observed literals include 0, 3, 9.
- `bindingValue` (managed value): Managed value associated with the binding key.

## Returns

No return value.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15379` is a placeholder. An idea? Open an issue.
