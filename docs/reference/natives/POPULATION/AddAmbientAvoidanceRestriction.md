---
name: AddAmbientAvoidanceRestriction
kind: native
category: POPULATION
status: experimental
confidence: probable
---

# AddAmbientAvoidanceRestriction

Adds an ambient avoidance restriction to a volume using two population masks and optional filters.

```lua
AddAmbientAvoidanceRestriction(volumeId: integer, firstMask: uint32, secondMask: uint32, restrictionKey: integer, firstFilter: integer, secondFilter: integer, restrictionMode: integer, compatibility: integer): void
```

## Parameters

- `volumeId` (integer): Existing volume identifier for the population restriction.
- `firstMask` (uint32): Population selection mask. The low 29 bits are retained. Meanings of individual bits are unconfirmed.
- `secondMask` (uint32): Population selection mask. The low 29 bits are retained. Meanings of individual bits are unconfirmed.
- `restrictionKey` (integer): Optional restriction lookup key. Zero omits the lookup. The key list is unconfirmed.
- `firstFilter` (integer): Filter value passed to a separate population restriction filter. The accepted values are unconfirmed.
- `secondFilter` (integer): Filter value passed to a separate population restriction filter. The accepted values are unconfirmed.
- `restrictionMode` (integer): Mode used to create the restriction entry. Zero occurs. Other modes are unconfirmed.
- `compatibility` (integer): Trailing script argument, observed as zero. Ignored in this version.

## Returns

No return value.

See also: RemoveAmbientAvoidanceRestriction, SetPedShouldIgnoreAvoidanceVolumes
