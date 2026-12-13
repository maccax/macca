---
name: IsLawIncidentActive
kind: native
category: LAW
status: experimental
confidence: strong
---

# IsLawIncidentActive

Checks whether the selected law incident exists for the player.

```lua
IsLawIncidentActive(playerPed: Ped, incidentKey: integer, includeFiltered: boolean): boolean
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `incidentKey` (integer): Law incident lookup key for this player. Zero selects the current entry.
- `includeFiltered` (boolean): True also accepts an incident normally excluded by the status filter. False applies the filter.

## Returns

True if the selected incident passes the requested status filter.

## Notes

Client only.

See also: GetTimeSinceLastSeenByLaw, HasPlayerBeenFoundByLawActiveSearch, GetCrimeDispatchTypeForPlayer
