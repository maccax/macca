---
name: DoesItemHaveValidBase
kind: native
category: MISC
status: stable
confidence: strong
---

# DoesItemHaveValidBase

Checks whether the indexed item resolves to a base object.

```lua
DoesItemHaveValidBase(item: integer): boolean
```

## Parameters

- `item` (integer): Script item index. Use an item obtained from an indexed item query.

## Returns

True if the indexed item resolves to a base object, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesItemHaveValidBase(0))
```
