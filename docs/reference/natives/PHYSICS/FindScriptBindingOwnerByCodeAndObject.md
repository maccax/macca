---
name: FindScriptBindingOwnerByCodeAndObject
kind: native
category: PHYSICS
status: stable
confidence: verified
---

# FindScriptBindingOwnerByCodeAndObject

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, bindingOut = FindScriptBindingOwnerByCodeAndObject(0, 0)
print(result, bindingOut)
```
