---
name: EnableControlAction
kind: native
category: PAD
status: stable
confidence: verified
---

# EnableControlAction

Enables the specified input action.

```lua
EnableControlAction(controlGroup: integer, controlHash: Hash): void
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.

## Returns

No return value.

## Notes

Client only. Checked in game on 19/12/2026: it gives back, in the same tick, a control cut by DisableControlAction with false. Cut with true, it was not given back. The names of the controls are in [controls.md](../../controls.md).

## Example

```lua
-- no jumping, except in the water
CreateThread(function()
    while true do
        DisableControlAction(0, 'input_jump', false)
        if IsEntityInWater(PlayerPedId()) then EnableControlAction(0, 'input_jump') end
        Wait(0)
    end
end)
```

See also: DisableControlAction, GetControlValue, IsControlReleased
