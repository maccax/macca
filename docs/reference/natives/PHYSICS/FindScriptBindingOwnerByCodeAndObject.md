---
name: FindScriptBindingOwnerByCodeAndObject
kind: native
category: PHYSICS
status: experimental
confidence: verified
---

# FindScriptBindingOwnerByCodeAndObject

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Finds a binding owner by code and exact reference. On failure, returns zero and writes -1.

```lua
FindScriptBindingOwnerByCodeAndObject(bindingCode: integer, bindingObject: int64): (integer, integer)
```

## Parameters

- `bindingCode` (integer): Binding code to look up.
- `bindingObject` (int64): Exact managed reference associated with the binding.

## Returns

- `result` (integer): Finds a binding owner by code and exact reference. On failure, returns zero and writes -1.
- `bindingOut` (integer): Matching binding ID, or -1 on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
FindScriptBindingOwnerByCodeAndObject(bindingCode, bindingObject)
```
