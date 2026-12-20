---
name: ThefeedRemoveItem
kind: function
category: HUD
status: stable
confidence: strong
---

# ThefeedRemoveItem

Removes a notification before its time.

```lua
ThefeedRemoveItem(id: integer): void
```

## Parameters

- `id` (integer): The number of the notification.

## Returns

No return value.

## Notes

Client only. RemoveNotification is the old name. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
ThefeedRemoveItem(id)
```

See also: EndTextCommandThefeedPostTicker
