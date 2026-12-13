---
name: GetPedIsGrappling
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedIsGrappling

Checks whether this ped is grappling another character.

```lua
GetPedIsGrappling(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if this ped is grappling another character, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
