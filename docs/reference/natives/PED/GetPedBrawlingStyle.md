---
name: GetPedBrawlingStyle
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedBrawlingStyle

Reads the ped's brawling style identifier.

```lua
GetPedBrawlingStyle(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped's brawling style identifier.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBrawlingStyle(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
