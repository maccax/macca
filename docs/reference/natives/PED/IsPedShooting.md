---
name: IsPedShooting
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedShooting

Checks whether the ped is firing a weapon.

```lua
IsPedShooting(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is firing a weapon, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
