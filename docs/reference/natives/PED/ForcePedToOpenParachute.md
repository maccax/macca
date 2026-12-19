---
name: ForcePedToOpenParachute
kind: native
category: PED
status: stable
confidence: strong
---

# ForcePedToOpenParachute

Requests that the ped deploy a parachute.

```lua
ForcePedToOpenParachute(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ForcePedToOpenParachute(PlayerPedId())
```

See also: DoesEntityExist, IsEntityAPed
