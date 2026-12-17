---
name: SetModularHudGameMessageVisible
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudGameMessageVisible

Shows or hides the banner at the top centre.

```lua
SetModularHudGameMessageVisible(visible: boolean): void
```

## Parameters

- `visible` (boolean): true shows it, false hides it.

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudGameMessageVisible(true)
```

See also: SetModularHudGameMessageText, StartModularHudScript
