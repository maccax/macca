---
name: AddPerscharsToItemSet
kind: native
category: PERSCHAR
status: experimental
confidence: verified
---

# AddPerscharsToItemSet

Adds persistent character handles to an existing item set up to its available capacity.

```lua
AddPerscharsToItemSet(itemSet: integer): void
```

## Parameters

- `itemSet` (integer): Existing item set with room for entities.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddPerscharsToItemSet(itemSet)
```
