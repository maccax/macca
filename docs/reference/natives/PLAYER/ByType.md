---
name: ByType
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# ByType

Looks up a protagonist's body-shape record by body type and writes whether it was found.

```lua
ByType(characterHash: Hash, bodyType: integer, foundOut: boolean output): body-shape record
```

## Parameters

- `characterHash` (Hash): Protagonist name or hash. Use 0x257E5BAC or 0x2FE5AF54, the two main characters.
- `bodyType` (integer): Body-shape type index. Known types use 0-16.
- `foundOut` (boolean output): Writable success flag. True selects the real record, false accompanies the default record.

## Returns

Body-shape record, or a default record if foundOut is false.

## Notes

A compatible binding for the game object or writable output is required.

See also: ByLevels
