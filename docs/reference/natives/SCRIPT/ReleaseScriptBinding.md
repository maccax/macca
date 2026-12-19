---
name: ReleaseScriptBinding
kind: native
category: SCRIPT
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseScriptBinding(0)
```
