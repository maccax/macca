---
name: IsIncidentValid
kind: native
category: MISC
status: experimental
confidence: strong
---

# IsIncidentValid

Tests whether the incident exists. An additional state check applies when the switch is false.

```lua
IsIncidentValid(incident: integer, skipStateCheck: boolean): boolean
```

## Parameters

- `incident` (integer): Identifier of an existing game incident.
- `skipStateCheck` (boolean): True skips the secondary incident-state rejection. False applies that check. Observed examples include false, true.

## Returns

True if the incident resolves and passes the selected state check.

## Notes

Client only.
