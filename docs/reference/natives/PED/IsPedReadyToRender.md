---
name: IsPedReadyToRender
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedReadyToRender

Checks whether the ped is ready to render.

```lua
IsPedReadyToRender(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is ready to render, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
