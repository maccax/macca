---
name: GetConstructedDiscoveredCharacterName
kind: native
category: PLAYER
status: stable
confidence: probable
---

# GetConstructedDiscoveredCharacterName

Builds a discovered character name identifier. Failure returns zero.

```lua
GetConstructedDiscoveredCharacterName(nameSource: int64, modelSelector: integer = 0, outfitSelector: integer): integer
```

## Parameters

- `nameSource` (int64): 64-bit model ID used to look up the name.
- `modelSelector` (integer): Selector for the model component of the name. Its meaning is provisional.
- `outfitSelector` (integer): Selector for the outfit component of the name. Its meaning is provisional.

## Returns

Constructed name identifier, or 0 on failure.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function discoveredName(source, outfit)
    return GetConstructedDiscoveredCharacterName(source, 0, outfit)
end
```
