---
name: SetScriptBindingPriority
kind: native
category: SCRIPT
status: experimental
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

Experimental client call.
