---
name: FindScriptBindingOwnerByCode
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# FindScriptBindingOwnerByCode

Looks up the owner of a binding by its code.

```lua
FindScriptBindingOwnerByCode(bindingCode: integer): (integer, integer)
```

## Parameters

- `bindingCode` (integer): 32-bit integer. The valid domain is unresolved.

## Returns

- `owner` (integer): Owner value, zero if absent.
- `binding` (integer): Associated binding number or -1.

## Notes

Client only.
