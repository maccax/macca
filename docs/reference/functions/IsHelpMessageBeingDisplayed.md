---
name: IsHelpMessageBeingDisplayed
kind: function
category: HUD
status: stable
confidence: strong
---

# IsHelpMessageBeingDisplayed

Tells whether a help text is shown.

```lua
IsHelpMessageBeingDisplayed(): boolean
```

## Returns

true while one is on the screen.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(IsHelpMessageBeingDisplayed())
```

See also: EndTextCommandDisplayHelp
