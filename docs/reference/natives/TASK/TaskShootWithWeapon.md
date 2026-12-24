---
name: TaskShootWithWeapon
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskShootWithWeapon

Makes a ped shoot, or only aim, at someone or at a point, at once and without moving.

```lua
TaskShootWithWeapon(ped: Ped, shootingData: table): void
```

## Parameters

- `ped` (Ped): Who shoots. They need a weapon in hand.
- `shootingData` (table): At what, and how. Its fields are below.

### The fields of `shootingData`

| Field | Type | Without it | Meaning |
|---|---|---|---|
| `mode` | integer | 1 | 1 shoots, 0 only aims. |
| `target` | entity |  | Who or what to shoot at. This one or coords. |
| `coords` | vector3 |  | A point to shoot at, instead of target. |
| `duration` | integer | -1 | Stops after that many milliseconds; -1: when you say so (ClearPedTasks). |
| `firingPattern` | name or hash | 0 | The rhythm, e.g. FIRING_PATTERN_FULL_AUTO; 0: the weapon's own. |

## Returns

No return value.

## Notes

Client only. Seen in game on 24/12/2026: the first shot leaves one to two seconds after the order (three the very first time, while the game loads the movement). The ped turns around by themselves, even with their back to the target, and stays where they are. With a pistol, eight to fifteen shots in eight seconds. For someone who moves, takes cover and chases, use TaskCombatPed.

## Example

```lua
-- He shoots at the player for three seconds, then aims at a point.
local function attack(guard)
    CreateThread(function()
        TaskShootWithWeapon(guard, { target = PlayerPedId(), duration = 3000 })
        Wait(3200)
        TaskShootWithWeapon(guard, { mode = 0, coords = vector3(-2036.0, -5670.0, 4.0) })
    end)
end
```

See also: TaskCombatPed, SetPedAccuracy, SetPedFiringPattern, GiveWeaponToPed, ClearPedTasks
