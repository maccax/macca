---
name: SetTextComponentFormat
kind: function
category: HUD
status: stable
confidence: strong
---

# SetTextComponentFormat

The old name of BeginTextCommandDisplayHelp.

```lua
SetTextComponentFormat(label: string): void
```

## Parameters

- `label` (string): STRING for a free text, or a key given to AddTextEntry.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetTextComponentFormat('STRING')
```

See also: BeginTextCommandDisplayHelp
