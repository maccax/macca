---
name: GetEntityFromItem
kind: native
category: MISC
status: stable
confidence: strong
---

# GetEntityFromItem

Resolves an indexed script item to its world entity. An item that does not exist gives a null reference.

```lua
GetEntityFromItem(item: integer): Entity
```

## Parameters

- `item` (integer): Script item index. Use an item obtained from an indexed item query.

## Returns

A world entity handle for the indexed item, or a null reference when there is none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityFromItem(0))
```
