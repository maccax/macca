---
name: GetPedIncidentItemMatchScore
kind: native
category: LAW
status: experimental
confidence: probable
---

# GetPedIncidentItemMatchScore

Returns the item match score for the specified ped and incident. A missing item definition returns zero.

```lua
GetPedIncidentItemMatchScore(ped: Ped, itemKey: integer, incidentKey: integer, active: boolean, optionB: boolean, optionC: boolean): number
```

## Parameters

- `ped` (Ped): Live ped in the world.
- `itemKey` (integer): Nonzero item definition key.
- `incidentKey` (integer): Incident key, zero selects the current incident.
- `active` (boolean): Whether the incident is active at the time of the check.
- `optionB` (boolean): Second option, effect not confirmed yet.
- `optionC` (boolean): Third option, effect not confirmed yet.

## Returns

Returns the item match score for the specified ped and incident. A missing item definition returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- itemKey: nonzero item definition key
-- incidentKey: incident key, zero selects the current incident
print(GetPedIncidentItemMatchScore(PlayerPedId(), itemKey, incidentKey, true, true, true))
```
