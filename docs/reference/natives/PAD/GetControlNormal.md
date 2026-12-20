---
name: GetControlNormal
kind: native
category: PAD
status: stable
confidence: verified
---

# GetControlNormal

Returns how far a stick, a trigger or the mouse is pushed.

```lua
GetControlNormal(controlGroup: integer, controlHash: Hash): number
```

## Parameters

- `controlGroup` (integer): Group of the controls; the game gives 0 or 2.
- `controlHash` (Hash): Name of the control, for example input_look_lr, or its key.

## Returns

From -1.0 to 1.0, 0.0 at rest.

## Notes

Client only. Seen in game on 19/12/2026. The names of the controls are in [controls.md](../../controls.md). A number from 0 to 360 is a control of the previous game: Macca reads its key or button by itself; see [controls-previous.md](../../controls-previous.md).

## Example

```lua
CreateThread(function()
    while true do
        Wait(0)
        local look = GetControlNormal(2, 'input_look_lr')
        if math.abs(look) > 0.5 then print(look) end
    end
end)
```

See also: IsControlPressed, SetControlValueNextFrame
