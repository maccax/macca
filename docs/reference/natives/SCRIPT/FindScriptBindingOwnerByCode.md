---
name: FindScriptBindingOwnerByCode
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# FindScriptBindingOwnerByCode

Looks up a script binding and supplies an additional result through caller-owned storage.

```lua
FindScriptBindingOwnerByCode(bindingCode: integer, output: script reference): integer
```

## Parameters

- `bindingCode` (integer): 32-bit integer. The valid domain is unresolved.
- `output` (script reference): Caller-owned writable output. Its complete layout is unresolved.

## Returns

A value of type integer.

## Notes

A complete Lua binding is unavailable.
