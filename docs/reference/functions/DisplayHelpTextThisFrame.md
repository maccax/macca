---
name: DisplayHelpTextThisFrame
kind: function
category: HUD
status: stable
confidence: strong
---

# DisplayHelpTextThisFrame

Shows a kept text as help, for this frame.

```lua
DisplayHelpTextThisFrame(label: string): void
```

## Parameters

- `label` (string): A key given to AddTextEntry.

## Returns

No return value.

## Notes

Client only. To call at every frame. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
AddTextEntry('MY_HELP', 'Press ~INPUT_CONTEXT~ to open')
DisplayHelpTextThisFrame('MY_HELP', false)
```

See also: EndTextCommandDisplayHelp
