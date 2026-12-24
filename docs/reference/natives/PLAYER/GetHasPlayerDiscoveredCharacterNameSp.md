---
name: GetHasPlayerDiscoveredCharacterNameSp
kind: native
category: PLAYER
status: stable
confidence: verified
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetHasPlayerDiscoveredCharacterNameSp(PlayerId(), 0, discoveryHash))
```

See also: GetPlayerIndex
