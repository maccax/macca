---
name: SetPedCapsule
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedCapsule

Changes the ped's collision capsule.

```lua
SetPedCapsule(ped: Ped, capsuleSize: number, capsuleOption: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `capsuleSize` (number): Size parameter for the collision capsule. The geometric interpretation remains unconfirmed.
- `capsuleOption` (boolean): Additional capsule switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
