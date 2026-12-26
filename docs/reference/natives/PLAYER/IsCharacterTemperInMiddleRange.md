---
name: IsCharacterTemperInMiddleRange
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsCharacterTemperInMiddleRange

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the temper level is between four and six inclusive. Returns false for a missing character.

```lua
IsCharacterTemperInMiddleRange(temperHash: Hash): boolean
```

## Parameters

- `temperHash` (Hash): Hash of the character whose temper is tracked.

## Returns

Checks whether the temper level is between four and six inclusive. Returns false for a missing character.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsCharacterTemperInMiddleRange(temperHash)
```
