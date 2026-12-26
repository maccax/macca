---
name: GetPerscharItemInSlot
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetPerscharItemInSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the item key stored in this persistent character slot, or zero if the lookup fails.

```lua
GetPerscharItemInSlot(characterKey: Hash, slot: integer): uint32
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `slot` (integer): Index from 0 to 22 in the character's items.

## Returns

Returns the item key stored in this persistent character slot, or zero if the lookup fails.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterKey: persistent character hash
-- slot: index from 0 to 22 in the character's items
print(GetPerscharItemInSlot(characterKey, slot))
```
