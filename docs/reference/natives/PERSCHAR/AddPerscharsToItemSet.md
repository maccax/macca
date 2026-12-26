---
name: AddPerscharsToItemSet
kind: native
category: PERSCHAR
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPerscharsToItemSet(0)
```
