---
name: IsPedStopped
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedStopped

Checks whether the ped has stopped moving.

```lua
IsPedStopped(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped has stopped moving, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
