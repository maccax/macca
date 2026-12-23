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
- `controlValue` (number): Input strength: 1.0 for a full press, -1.0 to 1.0 for a stick axis.

## Returns

true if the control input was accepted for the next frame, otherwise false.

## Notes

Client only. Call it at every frame for as long as you want to hold the control. Seen in game with group 0: input_move_ud at -1.0 walks forward (1.0 m in 900 ms), input_move_lr at 1.0 walks to the right (1.3 m), input_aim at 1.0 aims about one frame out of two, input_attack at 1.0 fires nothing, held or tapped, with eight weapons. Repeated for 120 ms on input_frontend_cancel (group 2), it closed the pause menu of the game (one try).

## Example

```lua
if IsCutscenePlaying() then
    SetControlValueNextFrame(0, "input_skip_cutscene", 1.0)
end
```

See also: IsCutscenePlaying
