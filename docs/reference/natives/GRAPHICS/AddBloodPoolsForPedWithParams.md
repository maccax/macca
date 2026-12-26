---
name: AddBloodPoolsForPedWithParams
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AddBloodPoolsForPedWithParams

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests blood-pool decals for a ped with configurable appearance.

```lua
AddBloodPoolsForPedWithParams(ped: Ped, poolA: number, poolB: number, poolC: number, surfaceHash: Hash): void
```

## Parameters

- `ped` (Ped): Live ped handle.
- `poolA` (number): First scalar in the pool appearance record. Its physical unit is not confirmed yet.
- `poolB` (number): Second scalar in the pool appearance record. Its physical unit is not confirmed yet.
- `poolC` (number): Third scalar in the pool appearance record. Its physical unit is not confirmed yet.
- `surfaceHash` (Hash): Optional appearance identifier. Zero selects the built-in default 0x6686685C. Its precise asset class is not confirmed yet.

## Returns

No return value.

See also: AddBloodPoolsForPed, AddBloodPool, AddBloodPool2
