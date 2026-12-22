---
name: RequestScreenFadeWithDefaultSettings
kind: native
category: PLAYER
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
RequestScreenFadeWithDefaultSettings(requestId)
```
