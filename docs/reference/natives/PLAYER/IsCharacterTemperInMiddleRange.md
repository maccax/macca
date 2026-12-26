---
name: IsCharacterTemperInMiddleRange
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsCharacterTemperInMiddleRange

Checks whether the temper level is between four and six inclusive. Returns false for a missing character.

```lua
IsCharacterTemperInMiddleRange(temperHash: Hash): boolean
```

## Parameters

- `temperHash` (Hash): Hash of the character whose temper is tracked.

## Returns

True if the character exists and has a temper level from 4 through 6.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsCharacterTemperInMiddleRange(temperHash))
```
