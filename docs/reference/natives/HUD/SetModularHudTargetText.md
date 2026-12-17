---
name: SetModularHudTargetText
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudTargetText

Sets the label of the time to beat, a text of the game, translated by it.

```lua
SetModularHudTargetText(textHash: Hash): void
```

## Parameters

- `textHash` (Hash): The key of a text of the game (0xf94a947f: "Time to beat").

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudTargetText(0xf94a947f)
```

See also: SetModularHudTargetTime
