---
name: IsIncidentValid
kind: native
category: MISC
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsIncidentValid(0, true))
```
