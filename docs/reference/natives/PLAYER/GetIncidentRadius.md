---
name: GetIncidentRadius
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetIncidentRadius

Returns the incident radius used by the distance check, or zero for a missing or inactive incident.

```lua
GetIncidentRadius(incidentId: integer): number
```

## Parameters

- `incidentId` (integer): ID of the incident whose radius is needed.

## Returns

Single-precision number. Reads the first radius used by a distance check when the selected record is in state 1.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetIncidentRadius(0))
```

See also: GetPlayerWantedLevel
