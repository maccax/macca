---
name: ClearPlayerCharacterNameDiscoveryAndSecondaryState
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ClearPlayerCharacterNameDiscoveryAndSecondaryState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears a name discovery and a second state in the same entry. The purpose of that state is unknown.

```lua
ClearPlayerCharacterNameDiscoveryAndSecondaryState(player: uint32, discoveryType: integer, discoveryHash: Hash): void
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
ClearPlayerCharacterNameDiscoveryAndSecondaryState(player, discoveryType, discoveryHash)
```
