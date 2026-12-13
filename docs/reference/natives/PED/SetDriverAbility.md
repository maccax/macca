---
name: SetDriverAbility
kind: native
category: PED
status: experimental
confidence: strong
---

# SetDriverAbility

Sets the ped's driving ability.

```lua
SetDriverAbility(ped: Ped, ability: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `ability` (number): Driving ability from 0 to 1 inclusive. Out-of-range values are ignored.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
