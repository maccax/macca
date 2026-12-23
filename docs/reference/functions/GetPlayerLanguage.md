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
GetPlayerLanguage(serverId: PlayerId): string
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.

## Returns

A short code: "en", "fr", "pt", "zh-Hans"... "en" when the player says nothing or is not there.

## Notes

Server only. It answers from playerConnecting on: a queue or a refusal can speak to each player. The player's own game says it when they join: use it for texts, nothing else. GetCurrentLanguage, on the client, is another language: that of the game itself.

## Example

```lua
local hello = { en = "Welcome!", fr = "Bienvenue !" }
RegisterNetEvent("my-shop:server:enter", function()
    TriggerClientEvent("my-shop:client:say", source, hello[GetPlayerLanguage(source)] or hello.en)
end)
```

See also: GetPlayerName, GetCurrentLanguage
