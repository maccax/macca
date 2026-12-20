---
name: IsControlReleased
kind: native
category: PAD
status: stable
confidence: strong
---

# IsControlReleased

Tests the current released state of an input action.

```lua
IsControlReleased(controlGroup: integer, controlHash: Hash): boolean
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.

## Returns

True while the action is released.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. The names of the controls are in [controls.md](../../controls.md). A number from 0 to 360 is a control of the previous game: Macca reads its key or button by itself; see [controls-previous.md](../../controls-previous.md).

## Example

```lua
print(IsControlReleased(0, controlHash))
```

See also: IsControlJustReleased, IsLookInverted, GetControlValue
