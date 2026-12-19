---
name: SetScriptBindingPriority
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# SetScriptBindingPriority

Links two different codes in the script context and sets the priority of the binding. The existing priority can affect updates.

```lua
SetScriptBindingPriority(sourceCode: uint32, targetCode: uint32, priority: integer): void
```

## Parameters

- `sourceCode` (uint32): First code in the association.
- `targetCode` (uint32): Second code in the association.
- `priority` (integer): Signed comparison value attached to the association.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptBindingPriority(0, 0, 0)
```
