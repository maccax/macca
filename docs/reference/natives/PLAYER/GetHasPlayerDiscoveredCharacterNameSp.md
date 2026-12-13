---
name: GetHasPlayerDiscoveredCharacterNameSp
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# GetHasPlayerDiscoveredCharacterNameSp

Checks whether the player has discovered this character name.

```lua
GetHasPlayerDiscoveredCharacterNameSp(player: uint32, discoveryType: integer, discoveryHash: Hash): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `discoveryType` (integer): Category of the name-discovery record. Observed values include 0, 3.
- `discoveryHash` (Hash): Identifier of the discoverable character name.

## Returns

true if the player has discovered this character name, otherwise false.

## Notes

Experimental.

See also: GetPlayerIndex
