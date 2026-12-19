---
name: DoesItemDefinitionExistInScope
kind: native
category: ITEMDATABASE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesItemDefinitionExistInScope(0, 0))
```
