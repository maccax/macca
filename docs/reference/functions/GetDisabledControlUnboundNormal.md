---
name: GetDisabledControlUnboundNormal
kind: function
category: PAD
status: stable
confidence: verified
---

# GetDisabledControlUnboundNormal

Like GetControlUnboundNormal, even when the control is disabled.

```lua
GetDisabledControlUnboundNormal(group: integer, control: Hash): number
```

## Parameters

- `group` (integer): The control group: 0 for the player, 2 for the menus.
- `control` (Hash): The control, by its name.

## Returns

How far the stick, the trigger or the mouse is pushed.

## Notes

Client only. The control must be cut with false as the last argument of DisableControlAction: with true, the key is consumed and reads as released. Checked in game on 19/12/2026 with a held key. A number from 0 to 360 is a control of the previous game: Macca reads its key or button by itself; see [controls-previous.md](../controls-previous.md).

## Example

```lua
DisableControlAction(0, 'input_look_lr', false)
local turn = GetDisabledControlUnboundNormal(0, 'input_look_lr')
```

See also: GetControlUnboundNormal, DisableControlAction
