---
name: IsCharacterTemperInUpperRange
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsCharacterTemperInUpperRange

Checks whether the character's temper level is at least 7.

```lua
IsCharacterTemperInUpperRange(characterHash: Hash): boolean
```

## Parameters

- `characterHash` (Hash): Persistent character key.

## Returns

True if the character's temper level is at least 7.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsCharacterTemperInUpperRange(characterHash))
```
