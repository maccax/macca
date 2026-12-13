---
name: GetPedsJacker
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedsJacker

Returns the ped taking the target's vehicle seat.

```lua
GetPedsJacker(ped: Ped): Ped
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the ped taking the seat, or 0 if there is none.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
