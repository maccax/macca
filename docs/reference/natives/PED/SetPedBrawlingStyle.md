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
- `styleHash` (Hash): How it fights with its fists, by its name or its hash: [values.md](../../values.md) has the 61 of them, for example "BS_BOUNCER" or "BS_GYM_BRO".

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the doorman of the club
local function doorman(guard)
    SetPedBrawlingStyle(guard, 'BS_BOUNCER')
end
```

See also: DoesEntityExist, IsEntityAPed
