---
name: SetInputExclusive
kind: native
category: PAD
status: stable
confidence: verified
---

# SetInputExclusive

Keeps a button for one control during this frame: the other actions of the game on the same button are off.

```lua
SetInputExclusive(controlGroup: integer, controlHash: Hash): void
```

## Parameters

- `controlGroup` (integer): The control group: 2 for the menus, 0 for the player.
- `controlHash` (Hash): The control, by its name, for example input_frontend_accept.

## Returns

No return value.

## Notes

Client only. Call it at every frame. Seen in game on 23/12/2026: it keeps the phone, the radio and the markers on the screen away from the D-pad. In a vehicle, the choice of the character (D-pad right), the radio (D-pad left held) and getting out (Y) still pass: turn them off with DisableControlAction.

## Example

```lua
-- While a menu is open, A and B only serve the menu.
local menuIsOpen = true
CreateThread(function()
    while menuIsOpen do
        SetInputExclusive(2, 'input_frontend_accept')
        SetInputExclusive(2, 'input_frontend_cancel')
        Wait(0)
    end
end)
```

See also: DisableControlAction, IsControlPressed, RegisterKeyMapping
