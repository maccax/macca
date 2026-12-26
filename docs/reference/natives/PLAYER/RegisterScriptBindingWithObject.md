---
name: RegisterScriptBindingWithObject
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# RegisterScriptBindingWithObject

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
RegisterScriptBindingWithObject(newBindingId, bindingCode, newBindingObject)
```
