---
name: CountInvestigatingGuardsInZone
kind: native
category: PED
status: stable
confidence: strong
---

# CountInvestigatingGuardsInZone

Counts guards that appear to be investigating in the chosen zone and radius.

```lua
CountInvestigatingGuardsInZone(guardZoneHash: Hash, center: vector3, searchRadius: number, includeState: boolean): integer
```

## Parameters

- `guardZoneHash` (Hash): Hash of an existing guard zone.
- `center` (vector3): Search center. A zero vector skips distance filtering.
- `searchRadius` (number): Inclusive search radius. Zero or less skips the distance check.
- `includeState` (boolean): Also include guards flagged as investigating outside the task check.

## Returns

The number of guards apparently investigating within the selected zone and radius.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CountInvestigatingGuardsInZone(guardZoneHash, GetEntityCoords(PlayerPedId()), 1.0, true))
```
