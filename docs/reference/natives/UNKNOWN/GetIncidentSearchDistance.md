---
name: GetIncidentSearchDistance
kind: native
category: UNKNOWN
status: stable
confidence: verified
---

# GetIncidentSearchDistance

Reads the search distance for an active incident. Returns zero for a missing or inactive record.

```lua
GetIncidentSearchDistance(incidentId: integer): number
```

## Parameters

- `incidentId` (integer): Incident identifier to check.

## Returns

Reads a floating-point property when the record is in state 1.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetIncidentSearchDistance(0))
```
