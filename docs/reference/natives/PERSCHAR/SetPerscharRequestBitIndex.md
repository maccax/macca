---
name: SetPerscharRequestBitIndex
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# SetPerscharRequestBitIndex

Stores the value used to choose a bit for a persistent character request. The purpose of the mask is not confirmed yet.

```lua
SetPerscharRequestBitIndex(characterKey: Hash, entryKey: uint32, bitIndex: uint32): void
```

## Parameters

- `characterKey` (Hash): Key used to look up the persistent character. 32-bit identifier for the lookup.
- `entryKey` (uint32): Lookup key of the entry. Unsigned integer input. Which values are valid is not known yet.
- `bitIndex` (uint32): Likely index, only the low five bits are used to form the mask.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPerscharRequestBitIndex(characterKey, 0, 0)
```
