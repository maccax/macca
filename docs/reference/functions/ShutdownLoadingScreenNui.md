---
name: ShutdownLoadingScreenNui
kind: function
category: NUI
status: stable
confidence: verified
---

# ShutdownLoadingScreenNui

Closes the server's loading screen at once, with a short fade, even when its resource declares loadscreen_manual_shutdown 'yes'.

```lua
ShutdownLoadingScreenNui(): void
```

## Returns

No return value.

## Notes

Client only. The loading screen is the page that a resource declares with loadscreen 'html/index.html' in its manifest: the first one by name; Macca imposes none, without one the game's own loading screen stays. Without one, Macca shows its own, which lists what is loading. It is shown over the game from the start, without keyboard or mouse, until the player has arrived. ShutdownLoadingScreen closes it earlier (unless loadscreen_manual_shutdown 'yes': then Macca leaves it open too), ShutdownLoadingScreenNui always. Does nothing once it is closed.

## Example

```lua
AddEventHandler('playerSpawned', function()
    ShutdownLoadingScreenNui()
end)
```

See also: SendLoadingScreenMessage, SendNUIMessage
