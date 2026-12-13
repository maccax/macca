---
name: HasModelLoaded
kind: function
category: STREAMING
status: stable
confidence: verified
---

# HasModelLoaded

Checks the current loading state of the model.

```lua
HasModelLoaded(model: Hash): boolean
```

## Parameters

- `model` (Hash): Model name or signed/unsigned 32-bit hash from the appropriate catalogue.

## Returns

true once the model is loaded, otherwise false.

## Notes

Client only.

## Example

```lua
CreateThread(function()
    RequestModel("akane")
    for frame = 1, 120 do
        if HasModelLoaded("akane") then print("akane"); break end
        Wait(0)
    end
end)
```

See also: RequestModel, SetModelAsNoLongerNeeded, IsModelValid
