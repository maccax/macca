---
name: AddPerscharsToItemSet
kind: native
category: PERSCHAR
status: experimental
confidence: verified
---

# AddPerscharsToItemSet

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
