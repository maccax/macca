---
name: GetCharacterNameLabelHash
kind: native
category: MISC
status: stable
confidence: strong
---

# GetCharacterNameLabelHash

Looks up the text label key for a character name.

```lua
GetCharacterNameLabelHash(characterKey: integer): Hash
```

## Parameters

- `characterKey` (integer): Character key in the name registry.

## Returns

Unsigned 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCharacterNameLabelHash(0))
```
