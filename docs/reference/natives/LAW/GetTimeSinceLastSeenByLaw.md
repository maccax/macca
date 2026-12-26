---
name: GetTimeSinceLastSeenByLaw
kind: native
category: LAW
status: stable
confidence: verified
---

# GetTimeSinceLastSeenByLaw

Reads the elapsed time since law officers last saw the player in the selected incident. Missing incident data yields zero.

```lua
GetTimeSinceLastSeenByLaw(playerPed: Ped, incidentKey: integer, includeFiltered: boolean = false): number
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `incidentKey` (integer): Law incident lookup key for this player. Zero selects the current entry.
- `includeFiltered` (boolean): True also accepts an incident normally excluded by the status filter. False applies the filter.

## Returns

Elapsed time, or 0.0 if unavailable. Its unit is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTimeSinceLastSeenByLaw(PlayerPedId(), 0))
```

See also: IsLawIncidentActive, HasPlayerBeenFoundByLawActiveSearch, GetCrimeDispatchTypeForPlayer
