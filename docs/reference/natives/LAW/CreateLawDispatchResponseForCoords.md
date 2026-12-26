---
name: CreateLawDispatchResponseForCoords
kind: native
category: LAW
status: stable
confidence: strong
---

# CreateLawDispatchResponseForCoords

Creates a dispatch response at world coordinates. Returns the response identifier, or -1 on initial lookup failure.

```lua
CreateLawDispatchResponseForCoords(playerPed: Ped, position: vector3, responseOption: integer, responseType: integer, combatProfile: Hash, incidentKey: integer, extraResponse: boolean): integer
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `position` (vector3): World-space position, in x, y, z order, in world units.
- `responseOption` (integer): Response creation option passed with the position. Zero is attested. Its effect is not confirmed yet.
- `responseType` (integer): Dispatch response selector passed to creation. Its enumeration is not confirmed yet.
- `combatProfile` (Hash): Name or key of the registered combat profile.
- `incidentKey` (integer): Law incident lookup key for this player. Zero selects the current entry.
- `extraResponse` (boolean): True enables an additional response update after creation. Its gameplay effect is not confirmed yet.

## Returns

Dispatch response identifier, or -1 on initial lookup failure.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateLawDispatchResponseForCoords(PlayerPedId(), GetEntityCoords(PlayerPedId()), 0, 0, combatProfile, 0, true))
```

See also: EnableDispatchLaw2, SetCustomLawDispatchResponse, ForceLawOnLocalPlayerImmediately
