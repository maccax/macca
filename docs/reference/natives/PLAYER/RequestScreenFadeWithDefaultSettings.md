---
name: RequestScreenFadeWithDefaultSettings
kind: native
category: PLAYER
status: stable
confidence: strong
---

# RequestScreenFadeWithDefaultSettings

Requests a screen fade using the dedicated channel's default settings.

```lua
RequestScreenFadeWithDefaultSettings(requestId: integer): void
```

## Parameters

- `requestId` (integer): Request ID to reuse when releasing the request.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestScreenFadeWithDefaultSettings(0)
```
