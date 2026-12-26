---
name: IsCharacterTemperInLowerRange
kind: native
category: PLAYER
status: stable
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

True if the character exists and has a temper level below 4.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsCharacterTemperInLowerRange(temperHash))
```
