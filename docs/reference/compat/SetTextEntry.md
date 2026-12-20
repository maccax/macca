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

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Seen in game on 20/12/2026.

## Example

```lua
SetTextEntry('STRING')
```

See also: BeginTextCommandDisplayText
