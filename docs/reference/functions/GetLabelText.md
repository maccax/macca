---
name: GetLabelText
kind: function
category: HUD
status: stable
confidence: verified
---

# GetLabelText

Gives the text of a label.

```lua
GetLabelText(key: string): string
```

## Parameters

- `key` (string): A name given to AddTextEntry, or a label of the game.

## Returns

The text, in the language of the player; the key itself when there is none.

## Notes

Client only. The labels of the previous game do not exist in the game. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetLabelText(GetDisplayNameFromVehicleModel("akane")))
```

See also: AddTextEntry, GetStreetNameFromHashKey, DoesTextLabelExist
