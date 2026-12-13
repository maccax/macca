---
name: GetPartnerCharacterPed
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPartnerCharacterPed

Returns the partner's world ped, or 0 if the partner is absent.

```lua
GetPartnerCharacterPed(): Ped
```

## Returns

The partner's world ped, or 0 if the partner is absent.

## Notes

Client only.

## Example

```lua
print(GetPartnerCharacterPed())
```

See also: PlayerPedId, RequestPlayerChangeToPerschar, GetCurrentPlayerId, QueryPerscharIndexFromHash
