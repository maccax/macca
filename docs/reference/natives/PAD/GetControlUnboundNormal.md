---
name: GetControlUnboundNormal
kind: native
category: PAD
status: stable
confidence: strong
---

# GetControlUnboundNormal

Samples the action value before the normalized reader clamps it.

```lua
GetControlUnboundNormal(controlGroup: integer, controlHash: Hash): number
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Observed literals include 2.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis. Observed literals include 0xA987235F (input_look_lr), 0xD2047988 (input_look_ud).

## Returns

Unitless action value before clamping. No fixed output interval has been established.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. The names of the controls are in [controls.md](../../controls.md). A number from 0 to 360 is a control of the previous game: Macca reads its key or button by itself; see [controls-previous.md](../../controls-previous.md).

## Example

```lua
print(GetControlUnboundNormal(0, controlHash))
```

See also: GetControlHowLongAgo, IsUsingKeyboardAndMouse, StopControlShake
