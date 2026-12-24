---
name: SetNightvision
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# SetNightvision

Turns night vision on or off.

```lua
SetNightvision(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): True to enable, false to disable.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- ten seconds of night vision
CreateThread(function()
    SetNightvision(true)
    Wait(10000)
    SetNightvision(false)
end)
```
