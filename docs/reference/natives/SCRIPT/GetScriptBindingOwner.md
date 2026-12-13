---
name: GetScriptBindingOwner
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetScriptBindingOwner

Returns the owning script identifier for a binding. A missing binding yields zero. Lookup may remove stale bindings.

```lua
GetScriptBindingOwner(bindingId: uint32): integer
```

## Parameters

- `bindingId` (uint32): Identifier of the binding to resolve. Unsigned integer input. Its valid application range is unresolved.

## Returns

Returns the owning script identifier for a binding.
