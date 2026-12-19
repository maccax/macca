---
name: SetIncidentResponseValue
kind: native
category: LAW
status: experimental
confidence: strong
---

# SetIncidentResponseValue

Overrides a floating-point law-response setting for a selected record in state 1. The flag controls an additional eligibility check.

```lua
SetIncidentResponseValue(incidentId: integer, value: number, override: boolean): void
```

## Parameters

- `incidentId` (integer): ID of an active incident.
- `value` (number): Response setting in unknown units.
- `override` (boolean): Extra check option, exact effect unconfirmed.

## Returns

No return value.

## Notes

Experimental client call.
