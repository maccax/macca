---
name: ClearPedInteractionFlagsByCategory
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearPedInteractionFlagsByCategory

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears interaction flags for the selected categories.

```lua
ClearPedInteractionFlagsByCategory(ped: Ped, interactionMask: uint32): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `interactionMask` (uint32): Category mask limited to the low 23 bits, from 0 to 8388607.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPedInteractionFlagsByCategory(ped, interactionMask)
```
