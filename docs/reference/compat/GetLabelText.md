---
name: GetLabelText
kind: function
category: HUD
status: stable
confidence: verified
---

# GetLabelText

Reads a text of the game: a name, a subtitle, a line of a menu.

```lua
GetLabelText(label: Hash): string
```

## Parameters

- `label` (Hash): The text, by the name of its label or its hash.

## Returns

The text, in the language of the player; 'NULL' when the game has none.

## Notes

Client only. From macca-compat.dll: the game has nothing for it. The game speaks 13 languages: nothing to translate. Half of the icons of the map have a text under their own name (blip_activity_golf). A text your resource added with AddTextEntry is read too.

## Example

```lua
local text = GetLabelText('blip_activity_airboat_tour')
if text ~= 'NULL' then print(text) end -- the name of this activity, in the language of the player
```

See also: DoesTextLabelExist, GetStreetNameFromHashKey
