---
name: GetConstructedDiscoveredCharacterName
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# GetConstructedDiscoveredCharacterName

Builds a discovered character name identifier. Failure returns zero.

```lua
GetConstructedDiscoveredCharacterName(nameSource: int64, modelSelector: integer, outfitSelector: integer): integer
```

## Parameters

- `nameSource` (int64): 64-bit input used to resolve the name source. Its domain is unconfirmed.
- `modelSelector` (integer): Selector for the model component of the name. Its meaning is provisional.
- `outfitSelector` (integer): Selector for the outfit component of the name. Its meaning is provisional.

## Returns

Constructed name identifier, or 0 on failure.

## Notes

Experimental.
