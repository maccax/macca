---
name: SetInputExclusive
kind: native
category: PAD
status: stable
confidence: strong
---

# SetInputExclusive

Requests exclusive input handling for one action.

```lua
SetInputExclusive(controlGroup: integer, controlHash: Hash): void
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Observed literals include 0.
- `controlHash` (Hash): Input action name or its 32-bit hash, for example input_look_lr for the horizontal look axis. Observed literals include 0xA987235F (input_look_lr), 0xD2047988 (input_look_ud), 0xE5840C9C.

## Returns

No return value.

## Notes

Client only. Call it every frame for each menu command a resource reads. Seen in game on 18/12/2026: with it, the pad's cross no longer brings up the game's phone behind a resource's menu; DisableControlAction did not prevent it. It does not stop the pause menu: SetPauseMenuDisabled does. The names of the controls are in [controls.md](../../controls.md).

## Example

```lua
-- While a menu is open, each frame: the menu commands it reads stay its own (the pad's cross no longer brings up the phone).
CreateThread(function()
    while menuOpen do
        for _, name in ipairs({ 'INPUT_FRONTEND_NAV_UP', 'INPUT_FRONTEND_NAV_DOWN', 'INPUT_FRONTEND_ACCEPT', 'INPUT_FRONTEND_CANCEL' }) do
            SetInputExclusive(2, joaat(name))
        end
        Wait(0)
    end
end)
```

See also: GetControlNormal, GetControlHowLongAgo, GetControlUnboundNormal, IsControlPressed
