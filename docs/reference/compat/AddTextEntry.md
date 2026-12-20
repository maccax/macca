---
name: AddTextEntry
kind: function
category: HUD
status: stable
confidence: verified
---

# AddTextEntry

Keeps a text under a name, for this resource.

```lua
AddTextEntry(key: string, text: string): void
```

## Parameters

- `key` (string): A name of your choice.
- `text` (string): The text; ~a~ and ~1~ take what is added later, in order.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Another resource does not see it. Seen in game on 20/12/2026.

## Example

```lua
AddTextEntry('MY_SPEED', 'Speed ~1~ km/h')
BeginTextCommandDisplayText('MY_SPEED')
AddTextComponentInteger(120)
EndTextCommandDisplayText(0.5, 0.9)
```

See also: BeginTextCommandDisplayText
