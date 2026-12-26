---
name: ClearPerscharOutfitIfMatching
kind: native
category: PED
status: stable
confidence: verified
---

# ClearPerscharOutfitIfMatching

Clears the persistent character's outfit override if its key matches. The change can propagate to linked records.

```lua
ClearPerscharOutfitIfMatching(characterHash: Hash, currentOutfit: Hash): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.
- `currentOutfit` (Hash): Outfit hash that must match the character's current outfit.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPerscharOutfitIfMatching(characterHash, currentOutfit)
```
