---
name: HasPlayerBeenFoundByLawActiveSearch
kind: native
category: LAW
status: experimental
confidence: strong
---

# HasPlayerBeenFoundByLawActiveSearch

Tests whether an active law search has recently located the player for this incident.

```lua
HasPlayerBeenFoundByLawActiveSearch(playerPed: Ped, incidentKey: integer, includeFiltered: boolean): boolean
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `incidentKey` (integer): Law incident lookup key for this player. Zero selects the current entry.
- `includeFiltered` (boolean): True also accepts an incident normally excluded by the status filter. False applies the filter.

## Returns

True if an incident record exists and the recorded search timestamp is less than 604,800,000 game milliseconds old (seven days).

## Notes

Client only.

See also: IsLawIncidentActive, GetTimeSinceLastSeenByLaw, GetCrimeDispatchTypeForPlayer
