---
name: IsCharacterNameKnownToPlayer
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# IsCharacterNameKnownToPlayer

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the player already knows the character's name through either recognition path.

```lua
IsCharacterNameKnownToPlayer(playerIndex: uint32, discoveryType: integer, discoveryHash: Hash): boolean
```

## Parameters

- `playerIndex` (uint32): Local player index.
- `discoveryType` (integer): Category returned with the discovery key.
- `discoveryHash` (Hash): Discoverable name hash.

## Returns

Checks whether the player already knows the character's name through either recognition path.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- playerIndex: local player index
-- discoveryType: category returned with the discovery key
-- discoveryHash: discoverable name hash
print(IsCharacterNameKnownToPlayer(playerIndex, discoveryType, discoveryHash))
```
