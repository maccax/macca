---
name: PlayFacialAnim
kind: native
category: PED
status: stable
confidence: verified
---

# PlayFacialAnim

Plays an animation of the face, over whatever the body does.

```lua
PlayFacialAnim(ped: Ped, animationHash: Hash, dictionaryHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `animationHash` (Hash): Identifier of the facial animation.
- `dictionaryHash` (Hash): Identifier of its animation dictionary.

## Returns

No return value.

## Notes

Client only. Seen in game on 24/12/2026, standing, walking and riding a motorbike, on men and women. Load the dictionary first: about half a second for this one. The mouth speaks from the first frame; the clip lasts 8.6 s and does not loop, so ask for it again every 8 seconds while the ped speaks. Asked again more often, it starts over each time and the mouth stays almost closed. To stop, play a calm face: gm_normal_base_01 closes the mouth in 0.2 s, on women too.

## Example

```lua
-- the ped speaks for about eight seconds, then closes its mouth
local TALK, CALM = 'scripted@complex_character_strands@csc_eco_moint@ig1_protest', 'face@face_human@gen_male@moods@base'
local ped = PlayerPedId()
RequestAnimDict(TALK)
RequestAnimDict(CALM)
while not (HasAnimDictLoaded(TALK) and HasAnimDictLoaded(CALM)) do Wait(0) end
PlayFacialAnim(ped, 'conversation_short_01_protester_01_face', TALK)
Wait(8000)
PlayFacialAnim(ped, 'gm_normal_base_01', CALM)
```

See also: SetPedCanUseAutoConversationLookat, ClearFacialIdleAnimOverride
