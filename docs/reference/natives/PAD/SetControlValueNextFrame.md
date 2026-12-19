---
name: SetControlValueNextFrame
kind: native
category: PAD
status: stable
confidence: verified
---

# SetControlValueNextFrame

Injects an action value into the next frame of input.

```lua
SetControlValueNextFrame(controlGroup: integer, controlHash: Hash, controlValue: number): boolean
```

## Parameters

- `controlGroup` (integer): Input group index. Group 0 is used for the cutscene skip action.
- `controlHash` (Hash): Action name or hash, for example "input_skip_cutscene".
- `controlValue` (number): Input strength. 1.0 is used for a full press.

## Returns

true if the control input was accepted for the next frame, otherwise false.

## Notes

Client only. Repeated for 120 ms on input_frontend_cancel (group 2), it closed the pause menu of the game (one try, 19/12/2026).

## Example

```lua
if IsCutscenePlaying() then
    SetControlValueNextFrame(0, "input_skip_cutscene", 1.0)
end
```

See also: IsCutscenePlaying
