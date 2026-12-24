---
name: SetPedPersonality
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedPersonality

Assigns a personality definition to the ped.

```lua
SetPedPersonality(ped: Ped, personalityHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `personalityHash` (Hash): The personality, by its name or its hash: [values.md](../../values.md) has the 297 of them, for example "standard_ped", "military" or "gym_bro".

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- this guard behaves like a soldier
local function soldier(guard)
    SetPedPersonality(guard, 'military')
end
```

See also: DoesEntityExist, IsEntityAPed
