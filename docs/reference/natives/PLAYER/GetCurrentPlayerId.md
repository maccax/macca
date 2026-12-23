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

Client only. Story identity hashes and model hashes belong to different domains. Jason is 0x257E5BAC and Lucia is 0x2FE5AF54.

## Example

```lua
local id = GetCurrentPlayerId()
print(id == GetHashKey("jason"))
```

See also: GetPartnerCharacterHash, GetPartnerCharacterPed, GetPlayerPerscharInfoHash, GetCharacterStatInt
