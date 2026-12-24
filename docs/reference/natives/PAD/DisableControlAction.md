---
name: DisableControlAction
kind: native
category: PAD
status: stable
confidence: verified
---

# DisableControlAction

Suppresses an input action for the current frame.

```lua
DisableControlAction(controlGroup: integer, actionHash: Hash, disableRelatedActions: boolean): void
```

## Parameters

- `controlGroup` (integer): The control group: 0 for the player, 2 for the menus.
- `actionHash` (Hash): The control, by its name.
- `disableRelatedActions` (boolean): false cuts this control alone. true also consumes the key itself: every control on that key is cut, and nothing can read it any more.

## Returns

No return value.

## Notes

Client only. Checked in game on 19/12/2026 with a held key. Repeat it every tick. To stop the player walking, cut input_move_ud and input_move_lr: input_move_up_only alone does not. To read a cut control, pass false here and use IsDisabledControlPressed. Alone, it does not stop the phone coming out behind a menu: SetInputExclusive does. The prompts the game shows in front of a ped go with their control: input_tag_target takes away Tag, input_interact_lockon_rob takes away Rob (23/12/2026). The names of the controls are in [controls.md](../../controls.md).

## Example

```lua
-- the player stands still for five seconds
CreateThread(function()
    local till = GetGameTimer() + 5000
    while GetGameTimer() < till do
        -- walking is two axes: forward/back and left/right
        DisableControlAction(0, 'input_move_ud', false)
        DisableControlAction(0, 'input_move_lr', false)
        Wait(0)
    end
end)
```

See also: IsDisabledControlPressed, IsControlPressed, EnableControlAction
