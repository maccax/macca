---
name: GetPlayerLanguage
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerLanguage

Gives the language a player chose in the launcher.

```lua
GetPlayerLanguage(serverId?: PlayerId): string
```

## Parameters

- `serverId` (PlayerId): On the server: the ID of the player, a decimal string works too. On the client: nothing, it is about this player.

## Returns

A short code: "en", "fr", "pt", "zh-Hans"... "en" when the player says nothing or is not there.

## Notes

Client and server. On the client, only the language of this player is known: the ID of another one raises an error. The server answers from playerConnecting on: a queue or a refusal can speak to each player. The player's own game says it when they join: use it for texts, nothing else. GetCurrentLanguage, on the client, is another language: that of the game itself.

## Example

```lua
-- client: the words of a page in the language of its player
local words = { en = { open = "Open" }, fr = { open = "Ouvrir" } }
SendNUIMessage({ words = words[GetPlayerLanguage()] or words.en })

-- server: a text for one player
local hello = { en = "Welcome!", fr = "Bienvenue !" }
RegisterNetEvent("my-shop:server:enter", function()
    TriggerClientEvent("my-shop:client:say", source, hello[GetPlayerLanguage(source)] or hello.en)
end)
```

See also: GetPlayerName, GetCurrentLanguage
