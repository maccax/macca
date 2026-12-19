---
name: GetPedGrappleState
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedGrappleState

Reads the ped's grapple state.

```lua
GetPedGrappleState(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped's grapple state.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedGrappleState(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
