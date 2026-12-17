---
name: SetModularHudPrimaryScoreVisible
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudPrimaryScoreVisible

Shows or hides the large number under the main timer.

```lua
SetModularHudPrimaryScoreVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): true shows it, false hides it.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudPrimaryScoreVisible(true)
```

See also: SetModularHudPrimaryScore, StartModularHudScript
