---
name: DoesIncidentUseAlternateSearchRange
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# DoesIncidentUseAlternateSearchRange

Checks the search range option of an active incident.

```lua
DoesIncidentUseAlternateSearchRange(incidentId: integer, override: boolean): boolean
```

## Parameters

- `incidentId` (integer): Incident identifier.
- `override` (boolean): True bypasses an initial exclusion check. The incident must still be active.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesIncidentUseAlternateSearchRange(0, true))
```
