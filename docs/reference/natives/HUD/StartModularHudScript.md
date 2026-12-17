---
name: StartModularHudScript
kind: native
category: HUD
status: stable
confidence: strong
---

# StartModularHudScript

Takes the game's race HUD (timers, position, banner) for the script. Call it once before the SetModularHud functions; false: another user has it, do nothing else.

```lua
StartModularHudScript(): boolean
```

## Returns

true if the HUD is now the script's.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
if StartModularHudScript() then
    SetModularHudPrimaryTime(0)
    SetModularHudPrimaryTimeVisible(true)
end
```

See also: StopModularHudScript
