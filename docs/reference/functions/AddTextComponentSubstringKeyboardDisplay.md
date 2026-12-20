---
name: AddTextComponentSubstringKeyboardDisplay
kind: function
category: HUD
status: stable
confidence: strong
---

# AddTextComponentSubstringKeyboardDisplay

The same as AddTextComponentSubstringPlayerName.

```lua
AddTextComponentSubstringKeyboardDisplay(text: string): void
```

## Parameters

- `text` (string): The text. ~r~ ~g~ ~b~ ~y~ ~p~ ~o~ ~c~ colour it, ~s~ goes back, ~n~ starts a new line, ~h~ makes it bold, ~INPUT_CONTEXT~ shows the key.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
AddTextComponentSubstringKeyboardDisplay('Hello')
```

See also: AddTextComponentSubstringPlayerName
