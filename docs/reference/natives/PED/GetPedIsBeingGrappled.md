---
name: GetPedIsBeingGrappled
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedIsBeingGrappled

Checks whether another character is grappling this ped.

```lua
GetPedIsBeingGrappled(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if another character is grappling this ped, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
