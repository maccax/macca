---
name: CountFilteredGuardsInZone
kind: native
category: PED
status: experimental
confidence: strong
---

# CountFilteredGuardsInZone

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Counts guards in the zone that pass the state and distance filters.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CountFilteredGuardsInZone(guardZoneHash, center, searchRadius, strict)
```
