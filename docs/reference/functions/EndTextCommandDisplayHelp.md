---
name: EndTextCommandDisplayHelp
kind: function
category: HUD
status: stable
confidence: verified
---

# EndTextCommandDisplayHelp

Shows the help text in a frame, at the top left.

```lua
EndTextCommandDisplayHelp(shape: integer, loop: boolean, beep: boolean, duration?: integer): void
```

## Parameters

- `shape` (integer): Read and ignored.
- `loop` (boolean): Read and ignored.
- `beep` (boolean): Read and ignored: no sound.
- `duration` (integer): Milliseconds; -1: 5 seconds, or as long as it is asked for at every frame.

## Returns

No return value.

## Notes

Client only. One help for all the resources: the last one wins. Asked for at every frame, it goes away as soon as you stop. ~INPUT_CONTEXT~ shows the key of the player's keyboard, or the button when they hold a controller. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
CreateThread(function()
    while true do
        BeginTextCommandDisplayHelp('STRING')
        AddTextComponentSubstringPlayerName('Press ~INPUT_CONTEXT~ to open the garage')
        EndTextCommandDisplayHelp(0, false, true, -1)
        if IsControlJustPressed(0, 38) then print('open') end
        Wait(0)
    end
end)
```

See also: BeginTextCommandDisplayHelp, DisplayHelpTextThisFrame, ClearHelp, IsControlJustPressed
