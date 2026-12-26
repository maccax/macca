---
name: AddBloodPool2
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AddBloodPool2

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests a blood pool with three scalar appearance settings.

```lua
AddBloodPool2(position: vector3, poolA: number, poolB: number, poolC: number, poolOption: boolean): void
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `poolA` (number): First scalar in the pool appearance record. Its physical unit is not confirmed yet.
- `poolB` (number): Second scalar in the pool appearance record. Its physical unit is not confirmed yet.
- `poolC` (number): Third scalar in the pool appearance record. Its physical unit is not confirmed yet.
- `poolOption` (boolean): Boolean copied into the pool appearance record. Its visual effect is not confirmed yet.

## Returns

No return value.

See also: AddBloodPoolsForPed, AddBloodPool, AddBloodPoolsForPedWithParams
