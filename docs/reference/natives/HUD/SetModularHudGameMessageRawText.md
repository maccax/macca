---
name: SetModularHudGameMessageRawText
kind: native
category: HUD
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModularHudGameMessageRawText(0)
```
