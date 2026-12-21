---
name: SetModularHudGameMessageRawText
kind: native
category: HUD
status: experimental
confidence: strong
---

# SetModularHudGameMessageRawText

Sets the game message text directly in the modular HUD.

```lua
SetModularHudGameMessageRawText(text: int64): void
```

## Parameters

- `text` (int64): Managed text object holding the text to display.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetModularHudGameMessageRawText(text)
```
