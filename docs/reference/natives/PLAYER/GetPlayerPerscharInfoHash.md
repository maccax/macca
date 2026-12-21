---
name: GetPlayerPerscharInfoHash
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPlayerPerscharInfoHash

Returns the persistent identity hash of the character controlled by the player.

```lua
GetPlayerPerscharInfoHash(player: uint32): Hash
```

## Parameters

- `player` (uint32): Local player index. GetPlayerIndex() returns 0 in single-player.

## Returns

The persistent identity hash of the character controlled by the player.

## Notes

Client only. Story identity hashes and model hashes belong to different domains. The two main characters are 0x257E5BAC and 0x2FE5AF54.

## Example

```lua
print(GetPlayerPerscharInfoHash(GetPlayerIndex()))
```

See also: GetPerscharIndexFromPedIndex, GetPartnerCharacterHash, GetPlayerIndex, PlayerPedId, GetCharacterStatInt, GetCurrentPlayerId
