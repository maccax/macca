---
name: SetCustomLawDispatchResponse
kind: native
category: LAW
status: experimental
confidence: strong
---

# SetCustomLawDispatchResponse

Selects the custom dispatch response for the player’s specified law incident.

```lua
SetCustomLawDispatchResponse(playerPed: Ped, responseHash: Hash, incidentKey: integer): void
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `responseHash` (Hash): Custom dispatch response key. Zero is used as well as named responses. Examples: 0, 1194638847, 625949657.
- `incidentKey` (integer): Law incident lookup key for this player. Zero selects the current entry.

## Returns

No return value.

## Notes

Client only.

See also: EnableDispatchLaw2, CreateLawDispatchResponseForCoords, ForceLawOnLocalPlayerImmediately
