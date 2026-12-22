---
name: IsCharacterTemperInLowerRange
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsCharacterTemperInLowerRange

Checks whether the character's temper level is below four. Returns false for a missing character.

```lua
IsCharacterTemperInLowerRange(temperHash: Hash): boolean
```

## Parameters

- `temperHash` (Hash): Hash of the character whose temper is tracked.

## Returns

Checks whether the character's temper level is below four. Returns false for a missing character.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsCharacterTemperInLowerRange(temperHash)
```
