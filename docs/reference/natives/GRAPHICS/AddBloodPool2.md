---
name: AddBloodPool2
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# AddBloodPool2

Requests a blood pool with three scalar appearance settings.

```lua
AddBloodPool2(position: vector3, poolA: number, poolB: number, poolC: number, poolOption: boolean): void
```

## Parameters

- `position` (vector3): World position in metres, in x, y, z order.
- `poolA` (number): First scalar in the pool appearance record. Its physical unit is unconfirmed.
- `poolB` (number): Second scalar in the pool appearance record. Its physical unit is unconfirmed.
- `poolC` (number): Third scalar in the pool appearance record. Its physical unit is unconfirmed.
- `poolOption` (boolean): Boolean copied into the pool appearance record. Its visual effect is unconfirmed.

## Returns

No return value.

See also: AddBloodPoolsForPed, AddBloodPool, AddBloodPoolsForPedWithParams
