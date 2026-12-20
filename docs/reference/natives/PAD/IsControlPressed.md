---
name: IsControlPressed
kind: native
category: PAD
status: stable
confidence: strong
---

# IsControlPressed

Checks whether an input action is held in a control group.

```lua
IsControlPressed(controlGroup: integer, actionHash: Hash): boolean
```

## Parameters

- `controlGroup` (integer): Input group identifier. Groups 0 and 2 occur in input queries. Observed values 0, 2.
- `actionHash` (Hash): 32-bit identifier of the input action to query or bind. Observed values include 0xB7BF12D, INPUT_GAME_MENU_CANCEL (0x308588E6), INPUT_GAME_MENU_DOWN (0x4403F97F), 0x53296B75, 0x5B9FD4E2, 0x65D24C98, 0x6E1F639B, 0x771D6E13, INPUT_FRONTEND_NAV_DOWN (0x78114AB3), 0x8A81C00C, INPUT_GAME_MENU_TAB_RIGHT_SECONDARY (0x8CC9CD42), INPUT_FRONTEND_NAV_UP (0x8CFFE0A1).

## Returns

True if an input action is held in a control group.

## Notes

Client only. Group 2 (menu commands) answers the keyboard and the pad alike: Macca turns the keyboard into a pad, so the game always sees a pad. Seen in game on 18/12/2026 with INPUT_FRONTEND_NAV_UP, NAV_DOWN, NAV_LEFT, NAV_RIGHT and ACCEPT. Pass the action as joaat('INPUT_...'). The names of the controls are in [controls.md](../../controls.md). A number from 0 to 360 is a control of the previous game: Macca reads its key or button by itself; see [controls-previous.md](../../controls-previous.md).

## Example

```lua
-- A menu: move with the arrows, the pad's D-pad or stick, confirm with Enter or A.
CreateThread(function()
    while true do
        if IsControlPressed(2, joaat('INPUT_FRONTEND_NAV_DOWN')) then
            print('down held')
        end
        Wait(0)
    end
end)
```

See also: IsControlJustPressed, DisableControlAction
