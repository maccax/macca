---
name: ClearPlayerDiscoveredCharacterName
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ClearPlayerDiscoveredCharacterName

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPlayerDiscoveredCharacterName(player, discoveryType, discoveryHash)
```
