---
name: IsCharacterTemperInUpperRange
kind: native
category: PLAYER
status: experimental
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

Checks whether the character's temper level is at least 7.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterHash: persistent character key
print(IsCharacterTemperInUpperRange(characterHash))
```
