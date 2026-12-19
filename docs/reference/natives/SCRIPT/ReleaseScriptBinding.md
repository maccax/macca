---
name: ReleaseScriptBinding
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ReleaseScriptBinding

Asks the script context to release an existing binding. It is unclear how long other references remain valid.

```lua
ReleaseScriptBinding(bindingId: uint32): void
```

## Parameters

- `bindingId` (uint32): ID returned when resolving the binding.

## Returns

No return value.

## Notes

Experimental client call.
