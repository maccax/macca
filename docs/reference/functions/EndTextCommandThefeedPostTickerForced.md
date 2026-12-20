---
name: EndTextCommandThefeedPostTickerForced
kind: function
category: HUD
status: stable
confidence: strong
---

# EndTextCommandThefeedPostTickerForced

The same as EndTextCommandThefeedPostTicker.

```lua
EndTextCommandThefeedPostTickerForced(blink?: boolean, brief?: boolean): integer
```

## Parameters

- `blink` (boolean): Read and ignored.
- `brief` (boolean): Read and ignored.

## Returns

Its number.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
EndTextCommandThefeedPostTickerForced(false, true)
```

See also: EndTextCommandThefeedPostTicker
