---
name: weaponDamageEvent
kind: event
side: server
cancellable: yes
---

# weaponDamageEvent

A player has hit another player's character, and the other one does not know it yet. Call CancelEvent() to refuse the hit: it never reaches them. sender is the number of the player who hits; data holds hitGlobalId (the character hit, for the server's entity functions), parentGlobalId (0 when it is the player who hits; otherwise the character of a script that hits, simulated by that player), weaponDamage (in health points) and weaponType (the hash of the weapon, 0 when unknown).

```lua
AddEventHandler('weaponDamageEvent', function(sender, data) end)
```

## Arguments

- `sender` (integer)
- `data` (table)

## Example

```lua
-- No damage in the safe zone.
AddEventHandler('weaponDamageEvent', function(sender, data)
    if #(GetEntityCoords(data.hitGlobalId) - SAFE_ZONE) < 50.0 then
        CancelEvent()
    end
end)
```

## Notes

Nothing is read while no resource listens: it costs nothing. The server's own checks come after (sync_playerDamage, 500 m, 30 hits per second). Hits on characters and vehicles of the population are not included.
