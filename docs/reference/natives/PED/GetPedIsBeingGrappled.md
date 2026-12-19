---
name: GetPedIsBeingGrappled
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedIsBeingGrappled(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
