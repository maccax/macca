---
name: GetPedsJacker
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedsJacker(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
