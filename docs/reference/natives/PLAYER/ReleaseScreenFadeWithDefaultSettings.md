---
name: ReleaseScreenFadeWithDefaultSettings
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseScreenFadeWithDefaultSettings(0)
```
