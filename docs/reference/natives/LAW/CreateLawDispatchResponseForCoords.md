---
name: CreateLawDispatchResponseForCoords
kind: native
category: LAW
status: experimental
confidence: probable
---

# CreateLawDispatchResponseForCoords

Creates a dispatch response at world coordinates. Returns the response identifier, or -1 on initial lookup failure.

```lua
CreateLawDispatchResponseForCoords(playerPed: Ped, position: vector3, responseOption: integer, responseType: integer, combatProfile: Hash, incidentKey: integer, extraResponse: boolean): integer
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `position` (vector3): World-space position, in x, y, z order, in world units.
- `responseOption` (integer): Response creation option passed with the position. Zero is attested. Its effect is unconfirmed.
- `responseType` (integer): Dispatch response selector passed to creation. Its enumeration is unconfirmed.
- `combatProfile` (Hash): Registered combat profile name or hash. One known name is "aggressive". Examples: 0xC91D8B07.
- `incidentKey` (integer): Law incident lookup key for this player. Zero selects the current entry.
- `extraResponse` (boolean): True enables an additional response update after creation. Its gameplay effect is unconfirmed.

## Returns

Dispatch response identifier, or -1 on initial lookup failure.

See also: EnableDispatchLaw2, SetCustomLawDispatchResponse, ForceLawOnLocalPlayerImmediately
