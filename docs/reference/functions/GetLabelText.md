---
name: GetLabelText
kind: function
category: HUD
status: stable
confidence: verified
---

# GetLabelText

Gives back the text it receives.

```lua
GetLabelText(text: string): string
```

## Parameters

- `text` (string): A text.

## Returns

The same text.

## Notes

Client only. For ported scripts: the text keys of the previous game do not exist in the game. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetLabelText(GetDisplayNameFromVehicleModel("akane")))
```

See also: GetDisplayNameFromVehicleModel
