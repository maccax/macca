---
name: SetPedHealthConfig
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedHealthConfig

Sets how much a ped can take, and fills its health up at once.

```lua
SetPedHealthConfig(ped: Ped, healthConfigHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `healthConfigHash` (Hash): How much it can take, by its name or its hash: [values.md](../../values.md) has the 63 of them, for example "HEALTH_GANG_COMPANION" (1,250 points) or "HEALTH_SP_PLAYER" (100).

## Returns

No return value.

## Notes

Client only. Tried in the game on 24/12/2026, all 63 of them. A passer-by has 150 points, and so do the ones called HEALTH_ENEMY_ and HEALTH_LAW_: they change nothing here. An unknown name leaves 150.

## Example

```lua
-- a gang leader who can take eight times more than the others
local function tough(leader)
    SetPedHealthConfig(leader, 'HEALTH_GANG_COMPANION')
end
```

See also: DoesEntityExist, IsEntityAPed
