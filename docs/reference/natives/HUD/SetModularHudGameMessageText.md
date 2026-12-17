---
name: SetModularHudGameMessageText
kind: native
category: HUD
status: stable
confidence: strong
---

# SetModularHudGameMessageText

Sets the text of the banner at the top centre, a text of the game, translated by it.

```lua
SetModularHudGameMessageText(textHash: Hash): void
```

## Parameters

- `textHash` (Hash): The key of a text of the game (0x912586b9: "New personal best").

## Returns

No return value.

## Notes

Client only. Call StartModularHudScript first, and keep the modular HUD (component 85) visible: hiding it hides every part of the race HUD.

## Example

```lua
SetModularHudGameMessageText(0x912586b9)
SetModularHudGameMessageVariant(0)
SetModularHudGameMessageVisible(true)
```

See also: SetModularHudGameMessageVisible, SetModularHudGameMessageVariant
