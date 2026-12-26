---
name: ClearPerscharOutfitIfMatching
kind: native
category: PED
status: experimental
confidence: verified
---

# ClearPerscharOutfitIfMatching

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPerscharOutfitIfMatching(characterHash, currentOutfit)
```
