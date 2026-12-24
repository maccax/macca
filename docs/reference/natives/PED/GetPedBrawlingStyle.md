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

The hash of the style that was given, even when the game has no such style: the value proves nothing.

## Notes

Client only. Tried in the game on 24/12/2026.

## Example

```lua
print(GetPedBrawlingStyle(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
