---
name: CreatePedPortrait
kind: function
category: GRAPHICS
status: stable
confidence: verified
---

# CreatePedPortrait

Takes a studio picture of a character: head and shoulders, in the clothes they wear, on a transparent background.

```lua
CreatePedPortrait(ped: Ped, expression: string = 'serious'): integer
```

## Parameters

- `ped` (Ped): The character: the player, or anyone the player's game knows.
- `expression` (string): 'serious', 'friendly', 'neutral' or 'aggressive'.

## Returns

The number of the portrait, for DrawPedPortrait and DeletePedPortrait. 0 when it could not be made, the console says why.

## Notes

Client only. Call it from a thread: the game makes the picture in two to three seconds, 512 by 512, one at a time. Four portraits at once, all resources together: give back the ones you no longer show. It shows the clothes of that moment; make another one after a change of clothes. A resource that stops gives its own back. Made by the game itself: nothing to download. Since Macca 0.7.2.

## Example

```lua
-- the identity card of the player, for ten seconds
CreateThread(function()
    local portrait = CreatePedPortrait(PlayerPedId())
    if portrait == 0 then return end
    local shown = GetGameTimer() + 10000
    while GetGameTimer() < shown do
        DrawPedPortrait(portrait, 0.15, 0.3, 0.2 / GetAspectRatio(), 0.2)
        Wait(0)
    end
    DeletePedPortrait(portrait)
end)
```

See also: DrawPedPortrait, DeletePedPortrait
