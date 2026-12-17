---
name: StopModularHudScript
kind: native
category: HUD
status: stable
confidence: strong
---

# StopModularHudScript

Gives the race HUD back to the game. Hide what you showed first.

```lua
StopModularHudScript(): void
```

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudPrimaryTimeVisible(false)
StopModularHudScript()
```

See also: StartModularHudScript
