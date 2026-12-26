---
name: playerConnecting
kind: event
side: server
cancellable: yes
---

# playerConnecting

A player asks to join. A resource can refuse them, or make them wait. Until they are let in they are not a player: GetPlayers() does not list them, and they have no ped. source is their number, which they keep once inside; GetPlayerName(source) and GetPlayerIdentifiers(source) already answer.

```lua
AddEventHandler('playerConnecting', function(playerName, setKickReason, deferrals) end)
```

## Arguments

- `playerName` (string)
- `setKickReason` (function)
- `deferrals` (table)

## Example

```lua
AddEventHandler('playerConnecting', function(playerName, setKickReason, deferrals)
    local player = source
    deferrals.defer()
    deferrals.update('Checking the allow list...')
    Wait(500)
    if isAllowed(GetPlayerIdentifiers(player)) then
        deferrals.done()
    else
        deferrals.done('This server is for members only.')
    end
end)
```

## Notes

setKickReason(text) then CancelEvent() refuses at once. To take your time: deferrals.defer() first, before any Wait; deferrals.update(text) shows a line of 400 characters at most, in the launcher while the game is closed, or on the loading screen, which stays open; deferrals.done() lets them in, deferrals.done(reason) refuses them. Every resource that deferred must say done. Without any update for 5 minutes, the player is refused; a resource that stops no longer holds anyone. If your handler has an error after defer, the player is refused at once, with the name of your resource: an allow list that breaks lets nobody in. deferrals.presentCard does not exist. A player who leaves while waiting has no name any more: check GetPlayerName(player) in a long queue. Players who wait take no slot: a full server (network_maxPlayers) still lets network_maxWaiting more of them knock. Nobody gets in without a slot: let through too early, they read that the server is full. Let in while they wait in the launcher, their game starts and their slot is kept for them (network_arrivalSeconds): GetPlayerName(player) still answers, and playerJoining comes once they are in the game. The example macca-example-queue is a complete queue to copy.
