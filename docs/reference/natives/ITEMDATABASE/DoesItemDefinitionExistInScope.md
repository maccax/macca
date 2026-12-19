---
name: DoesItemDefinitionExistInScope
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# DoesItemDefinitionExistInScope

Checks whether an item record resolves in the specified scope. Only the low eight bits of the scope are passed on.

```lua
DoesItemDefinitionExistInScope(scope: uint32, itemKey: integer): boolean
```

## Parameters

- `scope` (uint32): Scope selector narrowed to eight bits.
- `itemKey` (integer): Key of the item definition.

## Returns

Boolean. Checks whether an item record resolves in the specified scope.

## Notes

Experimental client call.
