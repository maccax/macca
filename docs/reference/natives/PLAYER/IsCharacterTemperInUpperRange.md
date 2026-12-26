---
name: IsCharacterTemperInUpperRange
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsCharacterTemperInUpperRange

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
