---
name: explosionEvent
kind: event
side: server
cancellable: yes
---

# explosionEvent

An explosion has gone off in a player's game, and the others do not see it yet. Call CancelEvent() to refuse it: it exists only for the player who caused it, with no damage to the others. sender is that player's number; data holds explosionType, damageScale (1.0 for the usual power), posX, posY and posZ.

```lua
AddEventHandler('explosionEvent', function(sender, data) end)
```

## Arguments

- `sender` (integer)
- `data` (table)

## Example

```lua
AddEventHandler('explosionEvent', function(sender, data)
    print(('player %d: explosion %d'):format(sender, data.explosionType))
    if not EXPLOSIONS_ALLOWED then
        CancelEvent()
    end
end)
```

## Notes

Nothing is read while no resource listens: it costs nothing. The server's own checks come after (sync_explosions and its limits).
