---
name: IsScriptBindingCountPositive
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# IsScriptBindingCountPositive

Returns true if the binding exists and its signed reference count is strictly positive.

```lua
IsScriptBindingCountPositive(bindingId: uint32): boolean
```

## Parameters

- `bindingId` (uint32): Identifier of the binding to resolve. Unsigned integer input. Its valid application range is unresolved.

## Returns

Returns true if the binding exists and its signed reference count is strictly positive.
