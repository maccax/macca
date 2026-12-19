---
name: SetPedBrawlingStyle
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedBrawlingStyle

Selects the ped's brawling style.

```lua
SetPedBrawlingStyle(ped: Ped, styleHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `styleHash` (Hash): Identifier of the requested style definition.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedBrawlingStyle(PlayerPedId(), styleHash)
```

See also: DoesEntityExist, IsEntityAPed
