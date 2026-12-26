---
name: ClearPlayerCharacterNameDiscoveryAndSecondaryState
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ClearPlayerCharacterNameDiscoveryAndSecondaryState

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPlayerCharacterNameDiscoveryAndSecondaryState(0, 0, discoveryHash)
```
