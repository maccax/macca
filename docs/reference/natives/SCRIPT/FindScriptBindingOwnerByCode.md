---
name: FindScriptBindingOwnerByCode
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# FindScriptBindingOwnerByCode

Looks up the owner of a binding by its code.

```lua
FindScriptBindingOwnerByCode(bindingCode: integer): (integer, integer)
```

## Parameters

- `bindingCode` (integer): 32-bit integer. Which values are valid is not known yet.

## Returns

- `owner` (integer): Owner value, zero if absent.
- `binding` (integer): Associated binding number or -1.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local owner, binding = FindScriptBindingOwnerByCode(0)
print(owner, binding)
```
