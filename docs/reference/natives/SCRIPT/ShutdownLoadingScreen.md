---
name: ShutdownLoadingScreen
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# ShutdownLoadingScreen

Shuts the game's loading screen down, and the server's loading screen with it (the page declared by a resource with loadscreen), unless that resource declares loadscreen_manual_shutdown 'yes'. If the game's sound was cut for the start, it comes back at the same time.

```lua
ShutdownLoadingScreen(): void
```

## Returns

No return value.

## Notes

Client only. Macca closes the loading screen once the player has arrived (the game camera has joined the player, or 30 s after the client is ready); call this to close it earlier, once your resource has placed the player. ShutdownLoadingScreenNui closes only the page.

## Example

```lua
AddEventHandler('playerSpawned', function()
    ShutdownLoadingScreen()
end)
```

See also: ShutdownLoadingScreenNui, SetLoadingScreenDone, GetIsLoadingScreenActive
