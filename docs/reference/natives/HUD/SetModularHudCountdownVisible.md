---
name: SetModularHudCountdownVisible
kind: native
category: HUD
status: experimental
confidence: probable
---

# SetModularHudCountdownVisible

Shows or hides the 3-2-1-GO countdown.

```lua
SetModularHudCountdownVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): true shows it, false hides it.

## Returns

No return value.

## Notes

Client only. The digits also need a script object of the game that cannot be made yet: not seen in game.

## Example

```lua
SetModularHudCountdownVisible(true)
```

See also: StartModularHudScript, StartModularHudScript
