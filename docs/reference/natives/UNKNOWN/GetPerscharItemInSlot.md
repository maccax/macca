---
name: GetPerscharItemInSlot
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetPerscharItemInSlot

Returns the item key stored in this persistent character slot, or zero if the lookup fails.

```lua
GetPerscharItemInSlot(characterKey: Hash, slot: integer): uint32
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `slot` (integer): Index from 0 to 22 in the character's items.

## Returns

The item key in the persistent character's slot, or 0 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharItemInSlot(characterKey, 0))
```
