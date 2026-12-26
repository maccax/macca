---
name: CountInvestigatingGuardsInZone
kind: native
category: PED
status: experimental
confidence: strong
---

# CountInvestigatingGuardsInZone

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Counts guards that appear to be investigating in the chosen zone and radius.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CountInvestigatingGuardsInZone(guardZoneHash, center, searchRadius, includeState)
```
