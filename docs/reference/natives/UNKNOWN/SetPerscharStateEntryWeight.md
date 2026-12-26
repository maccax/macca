---
name: SetPerscharStateEntryWeight
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# SetPerscharStateEntryWeight

Sets the weight of an existing persistent character state entry. Values outside the allowed range are ignored.

```lua
SetPerscharStateEntryWeight(characterKey: Hash, entryKey: Hash, weight: number): void
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `entryKey` (Hash): Nonzero character entry key.
- `weight` (number): Weight from 0 through 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPerscharStateEntryWeight(characterKey, entryKey, 1.0)
```
