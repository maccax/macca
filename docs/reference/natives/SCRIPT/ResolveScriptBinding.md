---
name: ResolveScriptBinding
kind: native
category: SCRIPT
status: stable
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

Client only. The client has no matching result marker. This call discards the result. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ResolveScriptBinding(0))
```
