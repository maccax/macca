---
name: GetPlayerCharacterNameByDiscovery
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPlayerCharacterNameByDiscovery

Returns a name key based on the local player's discoveries, with a fallback for an unknown character.

```lua
GetPlayerCharacterNameByDiscovery(nameModel: Model, outfitSelector: Hash, nameCharacter: Hash): Hash
```

## Parameters

- `nameModel` (Model): Registered 64-bit character model.
- `outfitSelector` (Hash): Outfit variant key used for name lookup. Zero allows fallback to the model.
- `nameCharacter` (Hash): Persistent character hash to look up first, or zero.

## Returns

Returns a name key based on the local player's discoveries, with a fallback for an unknown character.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayerCharacterNameByDiscovery('akane', outfitSelector, nameCharacter))
```
