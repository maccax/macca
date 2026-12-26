---
name: SetGameText
kind: function
category: HUD
status: stable
confidence: verified
---

# SetGameText

Changes a text of the game for this player, wherever the game shows it: a line of the pause menu, a place on the map, a prompt. It lasts as long as this resource runs.

```lua
SetGameText(label: Hash, text: string?): boolean
```

## Parameters

- `label` (Hash): The text of the game to change, by the name of its label or its hash. In the F8 console, gametexts tells the hash of the last texts the game showed.
- `text` (string?): Your text, 500 bytes at most, written as the game writes its own. nil gives back the one of the game.

## Returns

True when the game knows this label right now. False is not a refusal: the text of a mission is only known once the mission is loaded, and yours is kept for it.

## Notes

Client only. The game asks for a text when it builds a screen: set yours when your resource starts, a menu already open keeps the old one until it opens again. Your text is the same for every player, whatever their language: choose it with GetPlayerLanguage() if your server speaks several. When two resources change the same text, the last one wins, and the other one's comes back when it stops. The game keeps every text it was given until it closes: a counter that changes each second belongs in a page, not here. 8,192 different texts at most in one session.

## Example

```lua
-- The gun stores on the map get the name of your business.
SetGameText('blip_store_gun', 'Lucky Guns')

-- The text of the game is back.
SetGameText('blip_store_gun', nil)
```

See also: GetLabelText
