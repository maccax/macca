---
name: ReleaseScreenFadeWithDefaultSettings
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ReleaseScreenFadeWithDefaultSettings

Releases the default screen fade request with this ID.

```lua
ReleaseScreenFadeWithDefaultSettings(requestId: integer): void
```

## Parameters

- `requestId` (integer): Request ID to reuse when releasing the request.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ReleaseScreenFadeWithDefaultSettings(requestId)
```
