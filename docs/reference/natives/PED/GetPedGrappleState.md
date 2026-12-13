---
name: GetPedGrappleState
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedGrappleState

Reads the ped’s grapple state.

```lua
GetPedGrappleState(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped’s grapple state.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
