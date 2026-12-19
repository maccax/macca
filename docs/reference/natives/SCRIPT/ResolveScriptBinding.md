---
name: ResolveScriptBinding
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ResolveScriptBinding

Looks up a binding by key in the script context and returns its ID.

```lua
ResolveScriptBinding(lookupCode: uint32): uint32
```

## Parameters

- `lookupCode` (uint32): Key of the binding to look up.

## Returns

uint32 value.

## Notes

Experimental client call. The client has no matching result marker. This call discards the result.
