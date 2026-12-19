---
name: GetIncidentRadius
kind: native
category: PLAYER
status: experimental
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

Experimental client call.

See also: GetPlayerWantedLevel
