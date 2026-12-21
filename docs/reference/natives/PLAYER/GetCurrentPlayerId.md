---
name: GetCurrentPlayerId
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetCurrentPlayerId

Returns the identity hash of the current story protagonist.

```lua
GetCurrentPlayerId(): Hash
```

## Returns

The identity hash of the current story protagonist.

## Notes

Client only. Story identity hashes and model hashes belong to different domains. The two main characters are 0x257E5BAC and 0x2FE5AF54.

## Example

```lua
local id = GetCurrentPlayerId()
print(id == 0x257E5BAC)
```

See also: GetPartnerCharacterHash, GetPartnerCharacterPed, GetPlayerPerscharInfoHash, GetCharacterStatInt
