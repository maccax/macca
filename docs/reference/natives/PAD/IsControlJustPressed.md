---
name: IsControlJustPressed
kind: native
category: PAD
status: stable
confidence: strong
---

# IsControlJustPressed

Checks for the up-to-down transition of an input action on the current frame.

```lua
IsControlJustPressed(controlGroup: integer, actionHash: Hash): boolean
```

## Parameters

- `controlGroup` (integer): Input group identifier. Groups 0 and 2 occur in input queries. Observed values 0, 2.
- `actionHash` (Hash): 32-bit identifier of the input action to query or bind. Observed values 0x1C698089, INPUT_GAME_MENU_DOWN (0x4403F97F), INPUT_GAME_MENU_RIGHT (0x65F9EC5B), INPUT_GAME_MENU_UP (0x911CB09E), 0xA8F6DE66, INPUT_GAME_MENU_LEFT (0xAD7FCC5B), 0xD04E9FE2.

## Returns

True on the frame the input becomes pressed.

## Notes

Client only. Group 2 (menu commands) answers the keyboard and the pad alike: Macca turns the keyboard into a pad, so the game always sees a pad. Same reading as IsControlPressed, seen in game on 18/12/2026 with INPUT_FRONTEND_NAV_UP, NAV_DOWN, NAV_LEFT, NAV_RIGHT and ACCEPT. Pass the action as joaat('INPUT_...'). The names of the controls are in [controls.md](../../controls.md). A number from 0 to 360 is a control of the previous game: Macca reads its key or button by itself; see [controls-previous.md](../../controls-previous.md).

## Example

```lua
CreateThread(function()
    while true do
        if IsControlJustPressed(2, joaat('INPUT_FRONTEND_ACCEPT')) then
            print('confirmed')
        end
        Wait(0)
    end
end)
```

See also: IsControlPressed, DisableControlAction
