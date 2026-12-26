---
name: SetIncidentResponseValue
kind: native
category: LAW
status: stable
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
- `override` (boolean): Extra check option, exact effect not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetIncidentResponseValue(0, 1.0, true)
```
