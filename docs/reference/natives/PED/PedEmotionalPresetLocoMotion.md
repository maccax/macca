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
- `presetHash` (Hash): Identifier of the preset appropriate to this action. Observed values include 0x6E7A5CB7.
- `targetPed` (Ped): Other ped involved in the operation.
- `durationMs` (integer): Duration in milliseconds. -1 leaves the timed-expiry fields unset. Observed values include 10000, -1.
- `flags` (integer): Bit mask for this operation. The accepted combinations are only partially known. Observed values include 4.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- ten seconds of this mood, towards the player
local function moodTowardsMe(ped)
    PedEmotionalPresetLocoMotion(ped, 0x6E7A5CB7, PlayerPedId(), 10000)
end
```

See also: DoesEntityExist, IsEntityAPed
