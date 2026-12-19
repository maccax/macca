---
name: EVENT_NETWORK_COMMERCE_PURCHASE
kind: game-event
status: experimental
confidence: strong
---

# EVENT_NETWORK_COMMERCE_PURCHASE

The purchase service returns a transaction result.

```lua
AddEventHandler('EVENT_NETWORK_COMMERCE_PURCHASE', function(data) end)
```

## Data

- `productHash` (hash): Identifier of the product.
- `success` (boolean): Whether the operation succeeded.

Also sent to [gameEventTriggered](../events/gameEventTriggered.md), with its name first.

Not seen in game yet: when it is sent is read from the code of the game.
