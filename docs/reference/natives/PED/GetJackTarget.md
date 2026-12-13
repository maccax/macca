---
name: GetJackTarget
kind: native
category: PED
status: experimental
confidence: strong
---

# GetJackTarget

Returns the entity targeted by the ped’s vehicle-jacking action.

```lua
GetJackTarget(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the jacking target, or 0 if there is no target.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
