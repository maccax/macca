---
name: RegisterScriptBindingWithObject
kind: native
category: PLAYER
status: stable
confidence: strong
---

# RegisterScriptBindingWithObject

Registers a binding for the current owner with an ID, a lookup code and an optional object.

```lua
RegisterScriptBindingWithObject(newBindingId: uint32, bindingCode: integer, newBindingObject: int64): void
```

## Parameters

- `newBindingId` (uint32): Unused ID of the binding to register.
- `bindingCode` (integer): Binding code to look up.
- `newBindingObject` (int64): Managed object to retain, or zero for an unbound object reference.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterScriptBindingWithObject(0, 0, 0)
```
