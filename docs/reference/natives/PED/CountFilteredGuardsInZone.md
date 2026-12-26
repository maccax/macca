---
name: CountFilteredGuardsInZone
kind: native
category: PED
status: stable
confidence: strong
---

# CountFilteredGuardsInZone

Counts guards in the zone that pass the state and distance filters.

```lua
CountFilteredGuardsInZone(guardZoneHash: Hash, center: vector3, searchRadius: number, strict: boolean): integer
```

## Parameters

- `guardZoneHash` (Hash): Hash of an existing guard zone.
- `center` (vector3): Search center. A zero vector skips distance filtering.
- `searchRadius` (number): Inclusive search radius. Zero or less skips the distance check.
- `strict` (boolean): True restricts the count to the narrower subset.

## Returns

The number of guards in the zone matching the state and distance filters.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CountFilteredGuardsInZone(guardZoneHash, GetEntityCoords(PlayerPedId()), 1.0, true))
```
