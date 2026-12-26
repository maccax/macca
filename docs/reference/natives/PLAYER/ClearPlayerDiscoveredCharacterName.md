---
name: ClearPlayerDiscoveredCharacterName
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ClearPlayerDiscoveredCharacterName

Clears a discovered character name in the selected category. A linked key may also be affected.

```lua
ClearPlayerDiscoveredCharacterName(player: uint32, discoveryType: integer, discoveryHash: Hash): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `discoveryType` (integer): Discovery category from 0 through 6.
- `discoveryHash` (Hash): Hash of the name to remove from the discovery list.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPlayerDiscoveredCharacterName(0, 0, discoveryHash)
```
