---
name: GetScriptBindingOwner
kind: native
category: SCRIPT
status: stable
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

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptBindingOwner(0))
```
