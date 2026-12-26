---
name: ByLevels
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# ByLevels

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a protagonist's body-shape record by muscle and weight level and writes whether it was found.

```lua
ByLevels(characterHash: Hash, muscleLevel: integer, weightLevel: integer, foundOut: boolean output): body-shape record
```

## Parameters

- `characterHash` (Hash): Protagonist name or hash. Use "jason" (0x257E5BAC) or "lucia" (0x2FE5AF54).
- `muscleLevel` (integer): Body-shape lookup level. Values 0-7 have been used for each dimension. This is a level, not a percentage.
- `weightLevel` (integer): Body-shape lookup level. Values 0-7 have been used for each dimension. This is a level, not a percentage.
- `foundOut` (boolean output): Writable success flag. True selects the real record, false accompanies the default record.

## Returns

Body-shape record, or a default record if foundOut is false.

## Notes

A compatible binding for the game object or writable output is required.

See also: ByType
