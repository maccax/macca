---
name: TaskGrapple
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskGrapple

A ped grabs another one, with the game's own hold. Grabbed, the player gets free by hammering X, on the keyboard as on the gamepad.

```lua
TaskGrapple(grappleData: table): integer
```

## Parameters

- `grappleData` (table): Who grabs whom. Its fields are below.

### The fields of `grappleData`

| Field | Type | Without it | Meaning |
|---|---|---|---|
| `ped` | entity | required | The ped who grabs. |
| `target` | entity | required | The ped to grab. It can be the player. |

## Returns

The integer 1, even when nothing starts: read GetPedGrappleState instead.

## Notes

Client only. Seen in game on 23/12/2026 with ag_beuz_m_00 and ag_beuz_f_00: the hold starts 0.2 to 4 seconds after the order, depending on where they stand. It lasts until the player gets free (about eight presses of X in two seconds) or until ClearPedTasksImmediately; it takes health away unless SetEntityProofs is set to 16. The game sometimes loses the order, about one time in 25 on the player and one time in five between two peds: read GetPedGrappleState after three seconds and give the order again. Two ordinary passers-by throw punches instead. The state can drop to 0 for one frame between two moves.

## Example

```lua
-- A zombie grabs the player, without the game's damage.
local function grab(zombie)
    CreateThread(function()
        local me = PlayerPedId()
        SetEntityProofs(me, 16, false)
        TaskGrapple({ ped = zombie, target = me })
        local start = GetGameTimer()
        while GetPedGrappleState(me) <= 0 and GetGameTimer() - start < 5000 do Wait(0) end
        -- Over when the state has stayed at 0 for half a second.
        start = GetGameTimer()
        while GetGameTimer() - start < 500 do
            if GetPedGrappleState(me) > 0 then start = GetGameTimer() end
            Wait(0)
        end
        SetEntityProofs(me, 0, false)
    end)
end
```

See also: GetPedGrappleState, GetPedGrappler, SetEntityProofs, ClearPedTasksImmediately
