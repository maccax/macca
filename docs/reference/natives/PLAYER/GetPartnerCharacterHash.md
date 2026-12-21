---
name: GetPartnerCharacterHash
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetPartnerCharacterHash

Looks up the story identity of the protagonist's partner.

```lua
GetPartnerCharacterHash(): Hash
```

## Returns

Partner identity hash, or 0 when unavailable.

## Notes

Client only. Story identity hashes and model hashes belong to different domains. The two main characters are 0x257E5BAC and 0x2FE5AF54.

## Example

```lua
print(GetPartnerCharacterHash())
```

See also: GetPlayerPerscharInfoHash, GetCurrentPlayerId
