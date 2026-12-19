---
name: GetJackTarget
kind: native
category: PED
status: stable
confidence: strong
---

# GetJackTarget

Returns the entity targeted by the ped's vehicle-jacking action.

```lua
GetJackTarget(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the jacking target, or 0 if there is no target.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetJackTarget(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
