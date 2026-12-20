---
name: UpdateOnscreenKeyboard
kind: function
category: MISC
status: stable
confidence: verified
---

# UpdateOnscreenKeyboard

Tells where the player is with the keyboard of the previous game. Macca does not have it yet.

```lua
UpdateOnscreenKeyboard(): integer
```

## Returns

Always -1: nobody is typing.

## Notes

Client only. DisplayOnscreenKeyboard does not exist yet. To ask for a text, use a page. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(UpdateOnscreenKeyboard())
```
