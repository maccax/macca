---
name: DoesTextLabelExist
kind: function
category: HUD
status: stable
confidence: verified
---

# DoesTextLabelExist

Tells whether a text of the game exists.

```lua
DoesTextLabelExist(label: Hash): boolean
```

## Parameters

- `label` (Hash): The text, by the name of its label or its hash.

## Returns

True if the game has this text.

## Notes

Client only. From macca-compat.dll: the game has nothing for it.

## Example

```lua
if DoesTextLabelExist('blip_store_gun') then print(GetLabelText('blip_store_gun')) end
```

See also: GetLabelText
