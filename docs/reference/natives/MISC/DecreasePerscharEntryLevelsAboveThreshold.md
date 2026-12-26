---
name: DecreasePerscharEntryLevelsAboveThreshold
kind: native
category: MISC
status: stable
confidence: strong
---

# DecreasePerscharEntryLevelsAboveThreshold

Decreases each default entry level above the threshold by one for this persistent character. Returns true if any level changed.

```lua
DecreasePerscharEntryLevelsAboveThreshold(characterHash: Hash, threshold: integer): boolean
```

## Parameters

- `characterHash` (Hash): Persistent character key.
- `threshold` (integer): Levels must exceed this threshold, zero observed.

## Returns

True if at least one default entry level above the threshold decreased by one.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DecreasePerscharEntryLevelsAboveThreshold(characterHash, 0))
```
