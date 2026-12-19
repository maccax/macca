---
name: IsLawIncidentActive
kind: native
category: LAW
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsLawIncidentActive(PlayerPedId(), 0, true))
```

See also: GetTimeSinceLastSeenByLaw, HasPlayerBeenFoundByLawActiveSearch, GetCrimeDispatchTypeForPlayer
