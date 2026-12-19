---
name: GetVolumeLockIdFromRequest
kind: native
category: VOLUME
status: stable
confidence: strong
---

# GetVolumeLockIdFromRequest

Returns the short ID associated with a volume lock request, or zero if missing.

```lua
GetVolumeLockIdFromRequest(requestId: integer): uint32
```

## Parameters

- `requestId` (integer): Volume lock request ID.

## Returns

Unsigned integer. Returns an unsigned property for an identifier used in volume-lock requests.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumeLockIdFromRequest(0))
```
