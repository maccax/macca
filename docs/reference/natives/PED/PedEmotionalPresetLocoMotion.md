---
name: PedEmotionalPresetLocoMotion
kind: native
category: PED
status: stable
confidence: verified
---

# PedEmotionalPresetLocoMotion

Requests a locomotion preset with an optional target and expiry time.

```lua
PedEmotionalPresetLocoMotion(ped: Ped, presetHash: Hash, targetPed: Ped, durationMs: integer, flags: integer = 4): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `presetHash` (Hash): The mood, by its name or its hash: [values.md](../../values.md) has the 62 of them, for example "default_scared" or "default_angry". Load it first with RequestPedEmotionalPreset.
- `targetPed` (Ped): Other ped involved in the operation.
- `durationMs` (integer): Duration in milliseconds. -1 leaves the timed-expiry fields unset. Observed values include 10000, -1.
- `flags` (integer): Bit mask for this operation. The accepted combinations are only partially known. Observed values include 4.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- ten seconds of fear, towards the player
local function afraidOfMe(ped)
    CreateThread(function()
        RequestPedEmotionalPreset(ped, 'default_scared')
        while not HasPedEmotionalPresetLoaded(ped, 'default_scared') do Wait(0) end
        PedEmotionalPresetLocoMotion(ped, 'default_scared', PlayerPedId(), 10000)
    end)
end
```

See also: DoesEntityExist, IsEntityAPed
