---
name: SetLawIncidentCombatProfile
kind: native
category: POLICE
status: experimental
confidence: verified
---

# SetLawIncidentCombatProfile

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes a law incident's combat profile. Unknown keys are ignored and zero clears the selection.

```lua
SetLawIncidentCombatProfile(incidentId: integer, combatProfile: Hash): void
```

## Parameters

- `incidentId` (integer): Active incident ID.
- `combatProfile` (Hash): Known profile hash or zero to clear the selection.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetLawIncidentCombatProfile(incidentId, combatProfile)
```
