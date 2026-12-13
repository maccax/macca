---
name: GetPedGrappler
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedGrappler

Returns the ped grappling this character.

```lua
GetPedGrappler(ped: Ped): Ped
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the grappling ped, or 0 if the ped is not held.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
