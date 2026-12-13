---
name: GetPedSourceOfDeath
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedSourceOfDeath

Returns the entity recorded as the source of the ped’s death.

```lua
GetPedSourceOfDeath(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Entity recorded as the cause of death, or 0 if no source is available.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
