---
name: IsDisabledControlJustReleased
kind: function
category: PAD
status: stable
confidence: verified
---

# IsDisabledControlJustReleased

Like IsControlJustReleased, even when the control is disabled.

```lua
IsDisabledControlJustReleased(group: integer, control: Hash): boolean
```

## Parameters

- `group` (integer): The control group: 0 for the player, 2 for the menus.
- `control` (Hash): The control, by its name.

## Returns

true when the control has just been released.

## Notes

Client only. The control must be cut with false as the last argument of DisableControlAction: with true, the key is consumed and reads as released. Checked in game on 19/12/2026 with a held key. A number from 0 to 360 is a control of the previous game: Macca reads its key or button by itself; see [controls-previous.md](../controls-previous.md).

## Example

```lua
DisableControlAction(0, 'input_jump', false)
if IsDisabledControlJustReleased(0, 'input_jump') then
    print('jump, for my script only')
end
```

See also: IsControlJustReleased, DisableControlAction
