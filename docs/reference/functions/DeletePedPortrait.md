---
name: DeletePedPortrait
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# DeletePedPortrait

Gives a portrait back: its place is free for another one.

```lua
DeletePedPortrait(portrait: integer): void
```

## Parameters

- `portrait` (integer): The number CreatePedPortrait gave.

## Returns

No return value.

## Notes

Client only. The game holds four at once, all resources together. Since Macca 0.7.2.

## Example

```lua
CreateThread(function()
    local portrait = CreatePedPortrait(PlayerPedId())
    Wait(5000)
    DeletePedPortrait(portrait)
end)
```

See also: CreatePedPortrait, DrawPedPortrait
