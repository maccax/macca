---
name: SendLoadingScreenMessage
kind: function
category: NUI
status: stable
confidence: verified
---

# SendLoadingScreenMessage

Sends a message to the server's loading screen page.

```lua
SendLoadingScreenMessage(jsonString: string): boolean
```

## Parameters

- `jsonString` (string): JSON text delivered to the loading screen page as the data of a message event.

## Returns

true when the loading screen is still shown, false once it is closed.

## Notes

Client only. The page receives it with window.addEventListener('message', e => ...). The game also sends it the steps of the start: { type: 'loadingStep', step: 'game' | 'home' | 'world' | 'spawn', language: 'fr' } (the language the player chose in the launcher; home: the game waits for Enter, or A on a controller) and the lines of what is loading, { type: 'loadingLog', code: 'connecting' | 'downloading' | 'resources' | 'game' | 'home' | 'session' | 'player' | 'world' | 'scripts' | 'waiting' | 'spawn', language: 'fr', ... }.

## Example

```lua
SendLoadingScreenMessage(json.encode({ type = 'status', text = 'Loading the garage' }))
```

See also: ShutdownLoadingScreenNui, SendNUIMessage
