---
name: HasPedEmotionalPresetLoaded
kind: native
category: PED
status: stable
confidence: strong
---

# HasPedEmotionalPresetLoaded

Returns true when the preset no longer needs loading. For a valid ped, an unknown hash or a preset with no applicable resource also returns true.

```lua
HasPedEmotionalPresetLoaded(ped: Ped, presetHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `presetHash` (Hash): Identifier of the preset appropriate to this action.

## Returns

true if the emotional preset is loaded for the ped, otherwise false.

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
        Wait(10000)
        RemovePedEmotionalPreset(ped, 'default_scared')
    end)
end
```

See also: RequestPedEmotionalPreset, RemovePedEmotionalPreset
