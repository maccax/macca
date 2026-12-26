---
name: DecreasePerscharEntryLevelsAboveThreshold
kind: native
category: MISC
status: experimental
confidence: strong
---

# DecreasePerscharEntryLevelsAboveThreshold

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Decreases each default entry level above the threshold by one for this persistent character. Returns true if any level changed.

```lua
DecreasePerscharEntryLevelsAboveThreshold(characterHash: Hash, threshold: integer): boolean
```

## Parameters

- `characterHash` (Hash): Persistent character key.
- `threshold` (integer): Levels must exceed this threshold, zero observed.

## Returns

Decreases each default entry level above the threshold by one for this persistent character. Returns true if any level changed.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterHash: persistent character key
-- threshold: levels must exceed this threshold, zero observed
print(DecreasePerscharEntryLevelsAboveThreshold(characterHash, threshold))
```
