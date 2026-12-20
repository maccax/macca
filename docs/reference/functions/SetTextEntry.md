---
name: SetTextEntry
kind: function
category: HUD
status: stable
confidence: verified
---

# SetTextEntry

The old name of BeginTextCommandDisplayText.

```lua
SetTextEntry(label: string): void
```

## Parameters

- `label` (string): STRING for a free text, or a key given to AddTextEntry.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetTextEntry('STRING')
```

See also: BeginTextCommandDisplayText
