---
name: IsControlJustReleased
kind: native
category: PAD
status: stable
confidence: strong
---

# IsControlJustReleased

Tests the release transition of an input action.

```lua
IsControlJustReleased(controlGroup: integer, controlHash: Hash): boolean
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis.

## Returns

True on the transition from pressed to released.

## Notes

Client only. Group 2 (menu commands) answers the keyboard and the pad alike: Macca turns the keyboard into a pad, so the game always sees a pad. Same reading as IsControlPressed, seen in game on 18/12/2026 with INPUT_FRONTEND_NAV_UP, NAV_DOWN, NAV_LEFT, NAV_RIGHT and ACCEPT. Pass the action as joaat('INPUT_...'). The names of the controls are in [controls.md](../../controls.md). A number from 0 to 360 is a control of the previous game: Macca reads its key or button by itself; see [controls-previous.md](../../controls-previous.md).

## Example

```lua
CreateThread(function()
    while true do
        if IsControlJustReleased(2, joaat('INPUT_FRONTEND_CANCEL')) then
            print('back')
        end
        Wait(0)
    end
end)
```

See also: GetControlValue, IsControlReleased, EnableControlAction
