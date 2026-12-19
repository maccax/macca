---
name: GetPedGrappleStyle
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedGrappleStyle

Reads the ped's grapple style.

```lua
GetPedGrappleStyle(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped's grapple style.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedGrappleStyle(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
