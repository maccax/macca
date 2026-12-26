---
name: SetPerscharItemInSlot
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# SetPerscharItemInSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tries to assign an item to a persistent character slot and returns whether it succeeded.

```lua
SetPerscharItemInSlot(characterKey: Hash, itemKey: Hash, slot: integer): boolean
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `itemKey` (Hash): Nonzero item definition key.
- `slot` (integer): Index from 0 to 22 in the character's items.

## Returns

Tries to assign an item to a persistent character slot and returns whether it succeeded.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterKey: persistent character hash
-- itemKey: nonzero item definition key
-- slot: index from 0 to 22 in the character's items
print(SetPerscharItemInSlot(characterKey, itemKey, slot))
```
