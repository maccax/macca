---
name: GetTimeSinceLastSeenByLaw
kind: native
category: LAW
status: experimental
confidence: probable
---

# GetTimeSinceLastSeenByLaw

Reads the elapsed time since law officers last saw the player in the selected incident. Missing incident data yields zero.

```lua
GetTimeSinceLastSeenByLaw(playerPed: Ped, incidentKey: integer, includeFiltered: boolean): number
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `incidentKey` (integer): Law incident lookup key for this player. Zero selects the current entry.
- `includeFiltered` (boolean): True also accepts an incident normally excluded by the status filter. False applies the filter.

## Returns

Elapsed time, or 0.0 if unavailable. Its unit is unconfirmed.

See also: IsLawIncidentActive, HasPlayerBeenFoundByLawActiveSearch, GetCrimeDispatchTypeForPlayer
