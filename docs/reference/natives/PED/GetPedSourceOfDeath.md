---
name: GetPedSourceOfDeath
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedSourceOfDeath

Returns the entity recorded as the source of the ped's death.

```lua
GetPedSourceOfDeath(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Entity recorded as the cause of death, or 0 if no source is available.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedSourceOfDeath(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
