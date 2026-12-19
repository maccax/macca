---
name: GetCrimeDispatchTypeForPlayer
kind: native
category: LAW
status: stable
confidence: strong
---

# GetCrimeDispatchTypeForPlayer

Looks up the dispatch type of the player's incident. Possible fallback values include 0 and 0x51B1978E.

```lua
GetCrimeDispatchTypeForPlayer(playerPed: Ped, incidentKey: integer, includeFiltered: boolean): Hash
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `incidentKey` (integer): Law incident lookup key for this player. Zero selects the current entry.
- `includeFiltered` (boolean): True also accepts an incident normally excluded by the status filter. False applies the filter.

## Returns

32-bit dispatch type key. Zero can mean no matching response.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCrimeDispatchTypeForPlayer(PlayerPedId(), 0, true))
```

See also: IsLawIncidentActive, GetTimeSinceLastSeenByLaw, HasPlayerBeenFoundByLawActiveSearch
