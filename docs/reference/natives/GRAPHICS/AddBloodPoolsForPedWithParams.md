---
name: AddBloodPoolsForPedWithParams
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# AddBloodPoolsForPedWithParams

Requests blood-pool decals for a ped with configurable appearance.

```lua
AddBloodPoolsForPedWithParams(ped: Ped, poolA: number, poolB: number, poolC: number, surfaceHash: Hash): void
```

## Parameters

- `ped` (Ped): Live ped handle.
- `poolA` (number): First scalar in the pool appearance record. Its physical unit is unconfirmed.
- `poolB` (number): Second scalar in the pool appearance record. Its physical unit is unconfirmed.
- `poolC` (number): Third scalar in the pool appearance record. Its physical unit is unconfirmed.
- `surfaceHash` (Hash): Optional appearance identifier. Zero selects the built-in default 0x6686685C. Its precise asset class is unconfirmed.

## Returns

No return value.

See also: AddBloodPoolsForPed, AddBloodPool, AddBloodPool2
