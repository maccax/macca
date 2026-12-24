# Bones

The bones of a person, of a car and of a pistol, by the name that [GetEntityBoneIndexByName](natives/ENTITY/GetEntityBoneIndexByName.md) takes. The number it gives changes from one model to another: ask for it each time; -1 when the model does not have that bone.
To put an object in a hand or on a back, start with the first table: those are made for it. [GetWorldPositionOfEntityBone](natives/ENTITY/GetWorldPositionOfEntityBone.md) says where a bone is now. The place at rest is in metres from the middle of the model:
to the right, forward, up.

```lua
-- client: a bottle in my right hand
CreateThread(function()
    local ped = PlayerPedId()
    local bottle = CreateObject('prop_am_beer_barracho_bottle_01a_open', GetEntityCoords(ped), true)
    AttachEntityToEntity(bottle, ped, GetEntityBoneIndexByName(ped, 'PH_R_Hand'), vector3(0.0, 0.0, 0.0), vector3(0.0, 0.0, 0.0))
end)
```

## Person: where to attach things

| Name | What it is | Place at rest |
|---|---|---|
| `IK_L_Foot` | Foot, where the movement leads it, left | -0.161 0.010 -1.000 |
| `IK_L_Hand` | Hand, where the movement leads it, left | -0.563 0.139 0.106 |
| `IK_R_Foot` | Foot, where the movement leads it, right | 0.161 0.010 -1.000 |
| `IK_R_Hand` | Hand, where the movement leads it, right | 0.563 0.139 0.106 |
| `PH_BackpackPlayer` | Backpack | 0.000 -0.135 0.470 |
| `PH_CarriableChest` | Chest, to carry a load | 0.000 -0.037 0.526 |
| `PH_CarriableWaist` | Waist, to carry a load | 0.000 -0.012 0.056 |
| `PH_DuffleDrop_SM` | Duffel bag, small, about to be dropped | -0.006 -0.253 0.022 |
| `PH_DufflePlayer` | Duffel bag | -0.006 -0.253 0.022 |
| `PH_DufflePlayer_SM` | Duffel bag, small | -0.006 -0.253 0.022 |
| `PH_Glasses` | Glasses | -0.001 0.115 0.702 |
| `PH_GlassesRoot` | Glasses, hinge | -0.001 0.115 0.702 |
| `PH_Glasses_Loc` | Glasses, resting place | -0.003 0.112 0.699 |
| `PH_GroundReference` | Ground | 0.000 0.000 0.000 |
| `PH_HAT_LOC` | Hat, resting place | 0.002 -0.036 0.797 |
| `PH_Hat` | Hat | 0.000 0.015 0.649 |
| `PH_Head` | Head, to attach something | 0.000 0.029 0.738 |
| `PH_Headphone` | Headphones | 0.000 0.015 0.649 |
| `PH_Headphone_Loc` | Headphones, resting place | 0.002 -0.036 0.797 |
| `PH_L_Breast` | Chest, left | -0.113 0.110 0.366 |
| `PH_L_CarriableShoulder` | Shoulder, to carry a load, left | -0.023 -0.005 0.459 |
| `PH_L_Foot` | Foot, to attach something, left | -0.161 0.010 -1.000 |
| `PH_L_Footwear` | Shoe, left | -0.157 0.042 -1.018 |
| `PH_L_GroundReference` | Ground, left | -0.159 0.000 -1.000 |
| `PH_L_Hand` | Hand, to hold an object, left | -0.607 0.181 0.062 |
| `PH_L_HandToteForeStrap` | Bag carried by hand, front handle, left | -0.218 0.034 0.244 |
| `PH_L_HandToteForeStrapTarget` | Bag carried by hand, front handle, where it leads, left | -0.182 0.032 0.391 |
| `PH_L_HandTotePose` | Bag carried by hand, left | -0.180 -0.037 0.292 |
| `PH_L_HandToteRearStrap` | Bag carried by hand, back handle, left | -0.219 -0.106 0.243 |
| `PH_L_HandToteRearStrapTarget` | Bag carried by hand, back handle, where it leads, left | -0.162 -0.131 0.401 |
| `PH_L_Heel` | Heel, left | -0.157 -0.138 -0.999 |
| `PH_L_StrapHip` | Strap, at the hip, left | -0.145 -0.159 0.154 |
| `PH_L_StrapShoulder` | Strap, at the shoulder, left | -0.079 -0.154 0.487 |
| `PH_L_WristOut` | Wrist, outer side, left | -0.603 0.056 0.066 |
| `PH_L_WristTop` | Wrist, top, left | -0.633 0.139 0.177 |
| `PH_Look` | Where the eyes look from | 0.000 0.293 0.704 |
| `PH_R_Breast` | Chest, right | 0.121 0.121 0.366 |
| `PH_R_CarriableShoulder` | Shoulder, to carry a load, right | 0.023 -0.005 0.459 |
| `PH_R_Foot` | Foot, to attach something, right | 0.161 0.010 -1.000 |
| `PH_R_Footwear` | Shoe, right | 0.157 0.042 -1.018 |
| `PH_R_GroundReference` | Ground, right | 0.159 0.000 -1.000 |
| `PH_R_Hand` | Hand, to hold an object, right | 0.607 0.181 0.062 |
| `PH_R_HandToteForeStrap` | Bag carried by hand, front handle, right | 0.218 0.034 0.244 |
| `PH_R_HandToteForeStrapTarget` | Bag carried by hand, front handle, where it leads, right | 0.182 0.032 0.391 |
| `PH_R_HandTotePose` | Bag carried by hand, right | 0.180 -0.037 0.292 |
| `PH_R_HandToteRearStrap` | Bag carried by hand, back handle, right | 0.219 -0.106 0.243 |
| `PH_R_HandToteRearStrapTarget` | Bag carried by hand, back handle, where it leads, right | 0.162 -0.131 0.401 |
| `PH_R_Heel` | Heel, right | 0.156 -0.138 -0.999 |
| `PH_R_StrapHip` | Strap, at the hip, right | 0.145 -0.159 0.154 |
| `PH_R_StrapShoulder` | Strap, at the shoulder, right | 0.079 -0.154 0.487 |
| `PH_R_WristOut` | Wrist, outer side, right | 0.603 0.056 0.066 |
| `PH_R_WristTop` | Wrist, top, right | 0.633 0.139 0.177 |
| `PH_RifleSupport` | Rifle on the chest | 0.153 -0.151 0.494 |
| `PH_RifleSupport_Alt1` | Rifle on the chest, second way | -0.153 -0.151 0.494 |
| `PH_ScubaMask` | Diving mask | 0.000 0.015 0.649 |

## Person: the body

| Name | What it is | Place at rest |
|---|---|---|
| `SKEL_Head` | Head | 0.000 0.015 0.649 |
| `SKEL_L_Acromion` | Top of the shoulder, left | -0.114 -0.037 0.529 |
| `SKEL_L_Calf` | Calf, left | -0.128 -0.006 -0.482 |
| `SKEL_L_Clavicle` | Shoulder, inner end, left | -0.023 -0.005 0.459 |
| `SKEL_L_Collarbone` | Collarbone, left | -0.020 0.041 0.485 |
| `SKEL_L_Finger00` | Thumb, base, left | -0.547 0.169 0.097 |
| `SKEL_L_Finger01` | Thumb, middle, left | -0.550 0.218 0.079 |
| `SKEL_L_Finger02` | Thumb, tip, left | -0.555 0.245 0.062 |
| `SKEL_L_Finger10` | Index finger, in the palm, left | -0.566 0.168 0.106 |
| `SKEL_L_Finger11` | Index finger, base, left | -0.598 0.221 0.067 |
| `SKEL_L_Finger12` | Index finger, middle, left | -0.612 0.250 0.035 |
| `SKEL_L_Finger13` | Index finger, tip, left | -0.608 0.259 0.011 |
| `SKEL_L_Finger20` | Middle finger, in the palm, left | -0.576 0.160 0.100 |
| `SKEL_L_Finger21` | Middle finger, base, left | -0.614 0.200 0.058 |
| `SKEL_L_Finger22` | Middle finger, middle, left | -0.630 0.226 0.020 |
| `SKEL_L_Finger23` | Middle finger, tip, left | -0.624 0.235 -0.009 |
| `SKEL_L_Finger30` | Ring finger, in the palm, left | -0.583 0.147 0.095 |
| `SKEL_L_Finger31` | Ring finger, base, left | -0.617 0.176 0.049 |
| `SKEL_L_Finger32` | Ring finger, middle, left | -0.635 0.195 0.010 |
| `SKEL_L_Finger33` | Ring finger, tip, left | -0.632 0.205 -0.017 |
| `SKEL_L_Finger40` | Little finger, in the palm, left | -0.584 0.132 0.086 |
| `SKEL_L_Finger41` | Little finger, base, left | -0.617 0.152 0.039 |
| `SKEL_L_Finger42` | Little finger, middle, left | -0.629 0.161 0.005 |
| `SKEL_L_Finger43` | Little finger, tip, left | -0.631 0.168 -0.016 |
| `SKEL_L_Foot` | Foot, left | -0.159 -0.063 -0.902 |
| `SKEL_L_Forearm` | Forearm, left | -0.410 -0.007 0.255 |
| `SKEL_L_Hand` | Hand, left | -0.563 0.139 0.106 |
| `SKEL_L_Scapula` | Shoulder blade, left | -0.098 -0.101 0.509 |
| `SKEL_L_Thigh` | Thigh, left | -0.093 0.008 -0.038 |
| `SKEL_L_Toe0` | Toes, left | -0.164 0.082 -0.963 |
| `SKEL_L_Toe10` | Toes, middle, left | -0.125 0.116 -0.980 |
| `SKEL_L_Toe20` | Toes, tip, left | -0.196 0.100 -0.987 |
| `SKEL_L_UpperArm` | Upper arm, left | -0.186 -0.038 0.451 |
| `SKEL_Neck0` | Neck, base | 0.000 -0.037 0.526 |
| `SKEL_Neck1` | Neck, middle | 0.000 -0.012 0.564 |
| `SKEL_Neck2` | Neck, top | 0.000 0.004 0.604 |
| `SKEL_Pelvis` | Pelvis | 0.000 -0.012 0.056 |
| `SKEL_ROOT` | Root of the body | 0.000 -0.012 0.056 |
| `SKEL_R_Acromion` | Top of the shoulder, right | 0.114 -0.037 0.529 |
| `SKEL_R_Calf` | Calf, right | 0.128 -0.006 -0.482 |
| `SKEL_R_Clavicle` | Shoulder, inner end, right | 0.023 -0.005 0.459 |
| `SKEL_R_Collarbone` | Collarbone, right | 0.020 0.041 0.485 |
| `SKEL_R_Finger00` | Thumb, base, right | 0.547 0.169 0.097 |
| `SKEL_R_Finger01` | Thumb, middle, right | 0.550 0.218 0.079 |
| `SKEL_R_Finger02` | Thumb, tip, right | 0.555 0.245 0.062 |
| `SKEL_R_Finger10` | Index finger, in the palm, right | 0.566 0.168 0.106 |
| `SKEL_R_Finger11` | Index finger, base, right | 0.598 0.221 0.067 |
| `SKEL_R_Finger12` | Index finger, middle, right | 0.612 0.250 0.035 |
| `SKEL_R_Finger13` | Index finger, tip, right | 0.608 0.259 0.011 |
| `SKEL_R_Finger20` | Middle finger, in the palm, right | 0.576 0.160 0.100 |
| `SKEL_R_Finger21` | Middle finger, base, right | 0.614 0.200 0.058 |
| `SKEL_R_Finger22` | Middle finger, middle, right | 0.630 0.226 0.020 |
| `SKEL_R_Finger23` | Middle finger, tip, right | 0.624 0.235 -0.009 |
| `SKEL_R_Finger30` | Ring finger, in the palm, right | 0.583 0.147 0.095 |
| `SKEL_R_Finger31` | Ring finger, base, right | 0.617 0.176 0.049 |
| `SKEL_R_Finger32` | Ring finger, middle, right | 0.635 0.195 0.010 |
| `SKEL_R_Finger33` | Ring finger, tip, right | 0.632 0.205 -0.017 |
| `SKEL_R_Finger40` | Little finger, in the palm, right | 0.584 0.132 0.086 |
| `SKEL_R_Finger41` | Little finger, base, right | 0.617 0.152 0.039 |
| `SKEL_R_Finger42` | Little finger, middle, right | 0.629 0.161 0.005 |
| `SKEL_R_Finger43` | Little finger, tip, right | 0.631 0.168 -0.016 |
| `SKEL_R_Foot` | Foot, right | 0.159 -0.063 -0.902 |
| `SKEL_R_Forearm` | Forearm, right | 0.410 -0.007 0.255 |
| `SKEL_R_Hand` | Hand, right | 0.563 0.139 0.106 |
| `SKEL_R_Scapula` | Shoulder blade, right | 0.098 -0.101 0.509 |
| `SKEL_R_Thigh` | Thigh, right | 0.093 0.008 -0.038 |
| `SKEL_R_Toe0` | Toes, right | 0.164 0.082 -0.963 |
| `SKEL_R_Toe10` | Toes, middle, right | 0.125 0.116 -0.980 |
| `SKEL_R_Toe20` | Toes, tip, right | 0.196 0.100 -0.987 |
| `SKEL_R_UpperArm` | Upper arm, right | 0.186 -0.038 0.451 |
| `SKEL_Spine0` | Spine, 1, lower back | 0.000 -0.024 0.059 |
| `SKEL_Spine1` | Spine, 2 | 0.000 -0.019 0.118 |
| `SKEL_Spine2` | Spine, 3 | 0.000 -0.029 0.179 |
| `SKEL_Spine3` | Spine, 4, middle | 0.000 -0.045 0.245 |
| `SKEL_Spine4` | Spine, 5 | 0.000 -0.069 0.322 |
| `SKEL_Spine5` | Spine, 6 | 0.000 -0.075 0.421 |
| `SKEL_Spine6` | Spine, 7, between the shoulders | 0.000 -0.037 0.526 |
| `SKEL_Spine_Root` | Base of the spine | 0.000 -0.012 0.056 |

## Vehicle

| Name | What it is | Place at rest |
|---|---|---|
| `bonnet` | Bonnet | 0.000 0.877 0.323 |
| `bonnet_catch_l_pos1_attach` | Bonnet, left catch | -0.631 2.171 0.217 |
| `bonnet_catch_r_pos1_attach` | Bonnet, right catch | 0.631 2.171 0.217 |
| `bonnet_latch` | Bonnet, latch | 0.000 2.419 0.148 |
| `bonnet_lock` | Bonnet, lock | 0.000 2.325 0.151 |
| `bonnet_mesh` | Bonnet, visible part | 0.000 0.877 0.323 |
| `boot` | Boot | 0.000 -1.786 0.428 |
| `boot_breakin` | Boot, where it is forced | 0.000 -2.380 0.061 |
| `boot_latch` | Boot, latch | -0.000 -2.320 0.053 |
| `boot_lock` | Boot, lock | -0.000 -2.320 0.053 |
| `boot_mesh` | Boot, visible part | 0.000 -1.786 0.428 |
| `bootlight_m` | Boot light | -0.000 -1.831 0.379 |
| `bootlight_m_glass` | Boot light, glass | -0.000 -1.831 0.379 |
| `chassis` | Body of the car | 0.000 0.000 0.000 |
| `door_droop_dside_f` | Door, hanging, driver | -0.904 0.883 0.197 |
| `door_droop_dside_r` | Door, hanging, back, driver's side | -0.913 -0.250 0.201 |
| `door_droop_pside_f` | Door, hanging, front passenger | 0.904 0.883 0.197 |
| `door_droop_pside_r` | Door, hanging, back, passenger's side | 0.913 -0.250 0.201 |
| `door_dside_f` | Door, driver | -0.904 0.883 0.197 |
| `door_dside_r` | Door, back, driver's side | -0.913 -0.250 0.201 |
| `door_pside_f` | Door, front passenger | 0.904 0.883 0.197 |
| `door_pside_r` | Door, back, passenger's side | 0.913 -0.250 0.201 |
| `doorhandle_dside_f` | Door handle, driver | -0.914 -0.051 0.257 |
| `doorhandle_dside_r` | Door handle, back, driver's side | -0.919 -1.066 0.258 |
| `doorhandle_pside_f` | Door handle, front passenger | 0.914 -0.051 0.257 |
| `doorhandle_pside_r` | Door handle, back, passenger's side | 0.919 -1.066 0.258 |
| `engine` | Engine | 0.000 1.713 0.096 |
| `engine_belt` | Engine belt | 0.081 2.006 -0.070 |
| `engine_fan_mesh` | Engine fan | 0.000 2.164 -0.071 |
| `engine_fan_mover` | Engine fan, what turns it | 0.000 2.164 -0.071 |
| `engine_mesh` | Engine, visible part | 0.000 1.748 -0.396 |
| `engineblock` | Engine block | 0.000 1.748 -0.396 |
| `exhaust` | Exhaust, first way out | -0.540 -2.393 -0.346 |
| `exhaust_2` | Exhaust, second way out | 0.540 -2.393 -0.346 |
| `exhaust_midsec_engineRev` | Exhaust, middle, shaking with the engine | 0.000 0.000 -0.396 |
| `exhaust_midsec_mesh` | Exhaust, middle | 0.000 0.000 -0.396 |
| `exhaust_pipe_break` | Exhaust pipe, where it breaks | -0.212 -1.193 -0.387 |
| `exhaust_pipe_break_1` | Second exhaust pipe, where it breaks | 0.212 -1.193 -0.387 |
| `exhaust_pipe_lr` | Exhaust pipe, back left | -0.212 -1.193 -0.387 |
| `exhaust_pipe_rr` | Exhaust pipe, back right | 0.212 -1.193 -0.387 |
| `headlight_hi_l` | Headlight, full beam, left | -0.584 2.148 0.073 |
| `headlight_hi_r` | Headlight, full beam, right | 0.584 2.148 0.073 |
| `headlight_l` | Headlight, left | -0.737 2.126 0.084 |
| `headlight_l_glass` | Headlight glass, left | -0.737 2.126 0.084 |
| `headlight_r` | Headlight, right | 0.737 2.126 0.084 |
| `headlight_r_glass` | Headlight glass, right | 0.737 2.126 0.084 |
| `headlightcase_lf` | Headlight housing, front left | -0.669 2.172 0.086 |
| `headlightcase_rf` | Headlight housing, front right | 0.669 2.172 0.086 |
| `plate_f` | Licence plate, front | 0.000 2.457 -0.187 |
| `plate_r` | Licence plate, back | 0.001 -2.335 0.211 |
| `seat_back_lf` | Seat, backrest, front left | -0.409 -0.214 -0.169 |
| `seat_back_rf` | Seat, backrest, front right | 0.409 -0.214 -0.169 |
| `seat_base_lf` | Seat, base, front left | -0.409 0.047 -0.397 |
| `seat_base_lf_mover` | Seat, what slides it, front left | -0.409 0.047 -0.397 |
| `seat_base_rf` | Seat, base, front right | 0.409 0.047 -0.397 |
| `seat_base_rf_mover` | Seat, what slides it, front right | 0.409 0.047 -0.397 |
| `seat_dside_f` | Seat, where the person sits, driver | -0.410 0.072 -0.092 |
| `seat_dside_r` | Seat, where the person sits, back, driver's side | -0.461 -0.771 -0.059 |
| `seat_pside_f` | Seat, where the person sits, front passenger | 0.410 0.107 -0.092 |
| `seat_pside_r` | Seat, where the person sits, back, passenger's side | 0.463 -0.755 -0.059 |
| `seat_recline_lf_mover` | Seat, what reclines it, front left | -0.409 -0.214 -0.169 |
| `seat_recline_rf_mover` | Seat, what reclines it, front right | 0.409 -0.214 -0.169 |
| `steeringwheel` | Steering wheel | -0.409 0.469 0.252 |
| `taillight_l` | Tail light, left | -0.757 -2.198 0.254 |
| `taillight_l_glass` | Tail light glass, left | -0.757 -2.198 0.254 |
| `taillight_r` | Tail light, right | 0.757 -2.198 0.254 |
| `taillight_r_glass` | Tail light glass, right | 0.757 -2.198 0.254 |
| `wheel_lf` | Wheel, front left | -0.804 1.596 -0.233 |
| `wheel_lf_drive` | Wheel, what drives it, front left | -0.804 1.596 -0.233 |
| `wheel_lr` | Wheel, back left | -0.814 -1.444 -0.233 |
| `wheel_lr_drive` | Wheel, what drives it, back left | -0.814 -1.444 -0.233 |
| `wheel_rf` | Wheel, front right | 0.804 1.596 -0.233 |
| `wheel_rf_drive` | Wheel, what drives it, front right | 0.804 1.596 -0.233 |
| `wheel_rr` | Wheel, back right | 0.814 -1.444 -0.233 |
| `wheel_rr_drive` | Wheel, what drives it, back right | 0.814 -1.444 -0.233 |
| `wheel_turn_lf` | Wheel, what steers it, front left | -0.667 1.582 -0.009 |
| `wheel_turn_rf` | Wheel, what steers it, front right | 0.667 1.582 -0.009 |
| `window_lf` | Window, front left | -0.686 0.218 0.510 |
| `window_lf_mover` | Window, what lowers it, front left | -0.683 0.219 0.513 |
| `window_lm` | Window, middle left | -0.706 -1.018 0.481 |
| `window_lr` | Window, back left | -0.688 -0.596 0.508 |
| `window_lr_mover` | Window, what lowers it, back left | -0.688 -0.645 0.508 |
| `window_rf` | Window, front right | 0.686 0.218 0.510 |
| `window_rf_mover` | Window, what lowers it, front right | 0.683 0.219 0.513 |
| `window_rm` | Window, middle right | 0.706 -1.018 0.481 |
| `window_rr` | Window, back right | 0.688 -0.596 0.508 |
| `window_rr_mover` | Window, what lowers it, back right | 0.688 -0.645 0.508 |
| `windscreen` | Windscreen | 0.000 0.768 0.519 |
| `windscreen_r` | Rear window | 0.000 -1.429 0.567 |

## Weapon

| Name | What it is | Place at rest |
|---|---|---|
| `AAP_Barrel` | Barrel, its own fixing point | 0.000 0.000 0.000 |
| `AAP_Frame` | Frame, its own fixing point | 0.000 0.000 0.000 |
| `AAP_Mag` | Magazine, its own fixing point | 0.000 0.000 0.000 |
| `WAP_Barrel` | Barrel, where it is fitted | 0.002 -0.000 0.029 |
| `WAP_Frame` | Frame, where it is fitted | -0.015 0.000 0.029 |
| `WAP_Mag` | Magazine, where it is fitted | -0.023 0.000 0.021 |
| `WAP_Magwell` | Magazine well | -0.069 -0.000 -0.090 |
| `WAP_Muzzle` | Muzzle, where a silencer goes | 0.125 -0.000 0.000 |
| `WAP_PGrip` | Grip, where it is fitted | -0.042 -0.000 -0.033 |
| `WAP_Slide` | Slide, where it is fitted | -0.060 0.000 0.027 |
| `WAP_Trigger` | Trigger, where it is fitted | 0.001 -0.000 -0.009 |
| `Wpn_Anim_Ammo_01` | Cartridge 1, moving | 0.002 -0.000 0.029 |
| `Wpn_Anim_Ammo_02` | Cartridge 2, moving | -0.044 -0.000 0.020 |
| `Wpn_Anim_Ammo_03` | Cartridge 3, moving | -0.046 -0.000 0.010 |
| `Wpn_Anim_BarrelMove` | Barrel, sliding | 0.011 0.000 -0.011 |
| `Wpn_Anim_BarrelRotate` | Barrel, turning | 0.011 0.000 -0.020 |
| `Wpn_Anim_GripPrimary` | Main hand, moving | -0.049 0.000 -0.032 |
| `Wpn_Anim_GripSafety` | Grip safety, moving | -0.068 -0.000 -0.014 |
| `Wpn_Anim_GripSecondary` | Other hand, moving | -0.067 0.000 -0.003 |
| `Wpn_Anim_Hammer` | Hammer, moving | -0.069 -0.000 0.009 |
| `Wpn_Anim_Mag` | Magazine, moving | 0.000 0.000 0.000 |
| `Wpn_Anim_Mag_Release` | Magazine release, moving | -0.016 -0.012 -0.016 |
| `Wpn_Anim_Mag_Release_02` | Magazine release, other side, moving | -0.016 0.012 -0.016 |
| `Wpn_Anim_Safety` | Safety, moving | -0.075 0.011 0.005 |
| `Wpn_Anim_SlideStop` | Slide stop, moving | 0.005 0.010 0.010 |
| `Wpn_Holster` | Where it hangs in the holster | -0.008 0.000 0.010 |
| `Wpn_LOC_Ammo_01` | Cartridge 1 | 0.002 -0.000 0.029 |
| `Wpn_LOC_Ammo_02` | Cartridge 2 | -0.044 -0.000 0.020 |
| `Wpn_LOC_Ammo_03` | Cartridge 3 | -0.046 -0.000 0.010 |
| `Wpn_LOC_BarrelMove` | Barrel | 0.011 0.000 -0.011 |
| `Wpn_LOC_BarrelRotate` | Barrel, turning axis | 0.011 0.000 -0.020 |
| `Wpn_LOC_Follower_01` | Under the cartridges, 1 | -0.007 -0.000 -0.004 |
| `Wpn_LOC_Follower_02` | Under the cartridges, 2 | -0.008 -0.000 -0.009 |
| `Wpn_LOC_Follower_03` | Under the cartridges, 3 | -0.011 -0.000 -0.020 |
| `Wpn_LOC_Follower_04` | Under the cartridges, 4 | -0.014 -0.000 -0.030 |
| `Wpn_LOC_Follower_05` | Under the cartridges, 5 | -0.017 -0.000 -0.041 |
| `Wpn_LOC_GripPrimary` | Main hand | -0.049 0.000 -0.032 |
| `Wpn_LOC_GripSafety` | Grip safety | -0.068 -0.000 -0.014 |
| `Wpn_LOC_GripSecondary` | Other hand | -0.067 0.000 -0.003 |
| `Wpn_LOC_Hammer` | Hammer | -0.069 -0.000 0.009 |
| `Wpn_LOC_Mag` | Magazine | 0.000 0.000 0.000 |
| `Wpn_LOC_Mag_Release` | Magazine release | -0.016 -0.012 -0.016 |
| `Wpn_LOC_Mag_Release_02` | Magazine release, other side | -0.016 0.012 -0.016 |
| `Wpn_LOC_Safety` | Safety | -0.075 0.011 0.005 |
| `Wpn_LOC_SlideStop` | Slide stop | 0.005 0.010 0.010 |
| `Wpn_Main` | Whole weapon | 0.000 0.000 0.000 |
| `Wpn_Root` | Root of the weapon | 0.000 0.000 0.000 |
| `Wpn_VFX_Barrel` | Where the flash comes out | 0.125 -0.000 0.000 |
| `Wpn_VFX_Eject` | Where the case flies out | -0.038 0.000 0.032 |

## Helper bones, muscles and folds

The game moves them itself. Those of a car are on one model, a "buffalo": another one has others.

On a person: `BM_Chin`, `BM_Cleavage`, `BM_Head`, `BM_HoodCollar`, `BM_L_AnkleCounter`, `BM_L_Armpit`, `BM_L_Bicep`, `BM_L_BicepDefinition`, `BM_L_Bot_Breast`, `BM_L_Brachioradialis`, `BM_L_Breast`, `BM_L_Butt`, `BM_L_Calf`, `BM_L_Cheek`, `BM_L_Clavicle`, `BM_L_Deltoid`, `BM_L_DeltoidBack`, `BM_L_DeltoidDefinition`, `BM_L_DeltoidFront`, `BM_L_DeltoidMid`, `BM_L_Foot`, `BM_L_Forearm`, `BM_L_Hamstrings`, `BM_L_Mastoid0`, `BM_L_Mastoid1`, `BM_L_Mastoid2`, `BM_L_Metatarsals`, `BM_L_NeckBack0`, `BM_L_NeckBack1`, `BM_L_NeckBack2`, `BM_L_Pectoralis`, `BM_L_PectoralisLo`, `BM_L_Pelvis`, `BM_L_Quadriceps`, `BM_L_RearSpine0`, `BM_L_Scapula`, `BM_L_Sole`, `BM_L_Spine0`, `BM_L_Spine1`, `BM_L_Spine2`, `BM_L_Spine3`, `BM_L_Spine3Pinch`, `BM_L_Spine4`, `BM_L_Thigh`, `BM_L_ThighInner`, `BM_L_Toe`, `BM_L_ToeCrease`, `BM_L_Top_Breast`, `BM_L_Trap`, `BM_L_Trapezius`, `BM_L_Tricep`, `BM_L_UpperArm`, `BM_L_UpperArmLo`, `BM_Neck0`, `BM_Neck1`, `BM_Neck2`, `BM_Occipitalis`, `BM_R_AnkleCounter`, `BM_R_Armpit`, `BM_R_Bicep`, `BM_R_BicepDefinition`, `BM_R_Bot_Breast`, `BM_R_Brachioradialis`, `BM_R_Breast`, `BM_R_Butt`, `BM_R_Calf`, `BM_R_Cheek`, `BM_R_Clavicle`, `BM_R_Deltoid`, `BM_R_DeltoidBack`, `BM_R_DeltoidDefinition`, `BM_R_DeltoidFront`, `BM_R_DeltoidMid`, `BM_R_Foot`, `BM_R_Forearm`, `BM_R_Hamstrings`, `BM_R_Mastoid0`, `BM_R_Mastoid1`, `BM_R_Mastoid2`, `BM_R_Metatarsals`, `BM_R_NeckBack0`, `BM_R_NeckBack1`, `BM_R_NeckBack2`, `BM_R_Pectoralis`, `BM_R_PectoralisLo`, `BM_R_Pelvis`, `BM_R_Quadriceps`, `BM_R_RearSpine0`, `BM_R_Scapula`, `BM_R_Sole`, `BM_R_Spine0`, `BM_R_Spine1`, `BM_R_Spine2`, `BM_R_Spine3`, `BM_R_Spine3Pinch`, `BM_R_Spine4`, `BM_R_Thigh`, `BM_R_ThighInner`, `BM_R_Toe`, `BM_R_ToeCrease`, `BM_R_Top_Breast`, `BM_R_Trap`, `BM_R_Trapezius`, `BM_R_Tricep`, `BM_R_UpperArm`, `BM_R_UpperArmLo`, `BM_RearSpine0`, `BM_RearSpine1`, `BM_RearSpine2`, `BM_RearSpine3`, `BM_RearSpine4`, `BM_RearSpine5`, `BM_Spine0`, `BM_Spine1`, `BM_Spine2`, `BM_Spine3`, `BM_Spine4`, `BM_Spine5`, `BM_Stomach`, `BM_StomachUpper`, `BM_Stomach_L_low`, `BM_Stomach_R_low`, `BM_Stomach_WeaponTuck`, `BM_Stomach_low`, `BM_Throat0`, `BM_Throat1`, `BM_Throat2`, `BM_pelvis`, `BM_pelvisFront`, `BM_pelvisRear`, `BM_pelvisRearLo`, `CH_L_Hand`, `CH_R_Hand`, `Camera_Attach_Helper`, `Capsule_Offset`, `EO_L_Foot`, `EO_L_Toe`, `EO_R_Foot`, `EO_R_Toe`, `EarJaw_L`, `EarJaw_R`, `EarRig_L_Canal`, `EarRig_L_Inner`, `EarRig_L_Lobe`, `EarRig_L_Side`, `EarRig_L_Top`, `EarRig_R_Canal`, `EarRig_R_Inner`, `EarRig_R_Lobe`, `EarRig_R_Side`, `EarRig_R_Top`, `FB_Earring_L_Root`, `FB_Earring_R_Root`, `FB_Jaw`, `FB_L_MouthBag`, `FB_R_MouthBag`, `FB_Root`, `FB_Teeth_Additive_Bot`, `FB_Teeth_L_Canine00_Bot`, `FB_Teeth_L_Canine00_Top`, `FB_Teeth_L_Canine01_Bot`, `FB_Teeth_L_Canine01_Top`, `FB_Teeth_L_Incisor00_Bot`, `FB_Teeth_L_Incisor00_Top`, `FB_Teeth_L_Incisor01_Bot`, `FB_Teeth_L_Incisor01_Top`, `FB_Teeth_L_Incisor10_Bot`, `FB_Teeth_L_Incisor10_Top`, `FB_Teeth_L_Incisor11_Bot`, `FB_Teeth_L_Incisor11_Top`, `FB_Teeth_Main_Bot`, `FB_Teeth_Main_Top`, `FB_Teeth_R_Canine00_Bot`, `FB_Teeth_R_Canine00_Top`, `FB_Teeth_R_Canine01_Bot`, `FB_Teeth_R_Canine01_Top`, `FB_Teeth_R_Incisor00_Bot`, `FB_Teeth_R_Incisor00_Top`, `FB_Teeth_R_Incisor01_Bot`, `FB_Teeth_R_Incisor01_Top`, `FB_Teeth_R_Incisor10_Bot`, `FB_Teeth_R_Incisor10_Top`, `FB_Teeth_R_Incisor11_Bot`, `FB_Teeth_R_Incisor11_Top`, `FB_Teeth_Root_Bot`, `FB_Teeth_Root_Top`, `FB_Tongue00`, `FB_Tongue01`, `FB_Tongue01_L`, `FB_Tongue01_R`, `FB_Tongue02`, `FB_Tongue02_L`, `FB_Tongue02_R`, `FB_Tongue03`, `FB_Tongue03_L`, `FB_Tongue03_R`, `FB_Tongue_Root`, `HH_L_BackUpper`, `HH_L_BackUpper_Root`, `HH_L_Hand`, `HH_L_Hand_Root`, `HH_L_WaistRear`, `HH_L_WaistRear_Root`, `HH_R_BackUpper`, `HH_R_BackUpper_02`, `HH_R_BackUpper_Gun`, `HH_R_BackUpper_Root`, `HH_R_ChestFront`, `HH_R_ChestFront_Root`, `HH_R_Hand`, `HH_R_Hand_Root`, `HH_R_ThighSide`, `HH_R_WaistFront`, `HH_R_WaistFront_Reverse`, `HH_R_WaistFront_Reverse_Root`, `HH_R_WaistFront_Root`, `HH_R_WaistRear`, `HH_R_WaistRear_Root`, `HH_R_WaistSide`, `HH_R_WaistSide_Root`, `MH_HoodCollar`, `MH_L_ArmPit`, `MH_L_Bicep`, `MH_L_BicepBulge`, `MH_L_Butt`, `MH_L_Calf`, `MH_L_Collarbone`, `MH_L_ElbowCrease`, `MH_L_ElbowLower`, `MH_L_ElbowUpper`, `MH_L_Finger00`, `MH_L_Finger01`, `MH_L_Finger01Bulge`, `MH_L_Finger01Top`, `MH_L_Finger10Bulge`, `MH_L_Finger10Stretch`, `MH_L_Finger10Top`, `MH_L_Finger11`, `MH_L_Finger20Bulge`, `MH_L_Finger20Top`, `MH_L_Finger21`, `MH_L_Finger30Bulge`, `MH_L_Finger30Top`, `MH_L_Finger31`, `MH_L_Finger40Bulge`, `MH_L_Finger40Top`, `MH_L_Finger41`, `MH_L_ForearmUpper`, `MH_L_HandSide`, `MH_L_HeelFoot`, `MH_L_Hip`, `MH_L_HipFront`, `MH_L_HipSide`, `MH_L_HoodCollar1`, `MH_L_HumerusHead`, `MH_L_InnerElbow`, `MH_L_JawFlexIn`, `MH_L_JawFlexOut`, `MH_L_Knee`, `MH_L_KneeCrease`, `MH_L_KneeRear`, `MH_L_Latissimus`, `MH_L_OuterElbow`, `MH_L_Pec`, `MH_L_PecUpper`, `MH_L_SCM`, `MH_L_SCM_Target`, `MH_L_Sterno`, `MH_L_Teres`, `MH_L_Thigh`, `MH_L_Toe`, `MH_L_Trap`, `MH_L_TrapeziusLo`, `MH_L_Tricep`, `MH_L_TricepLower`, `MH_L_Wrist`, `MH_L_WristVolumeIn`, `MH_L_WristVolumeLow`, `MH_L_WristVolumeOut`, `MH_L_WristVolumeSide`, `MH_L_WristVolumeTop`, `MH_NeckFlexRoot`, `MH_R_ArmPit`, `MH_R_Bicep`, `MH_R_BicepBulge`, `MH_R_Butt`, `MH_R_Calf`, `MH_R_Collarbone`, `MH_R_ElbowCrease`, `MH_R_ElbowLower`, `MH_R_ElbowUpper`, `MH_R_Finger00`, `MH_R_Finger01`, `MH_R_Finger01Bulge`, `MH_R_Finger01Top`, `MH_R_Finger10Bulge`, `MH_R_Finger10Stretch`, `MH_R_Finger10Top`, `MH_R_Finger11`, `MH_R_Finger20Bulge`, `MH_R_Finger20Top`, `MH_R_Finger21`, `MH_R_Finger30Bulge`, `MH_R_Finger30Top`, `MH_R_Finger31`, `MH_R_Finger40Bulge`, `MH_R_Finger40Top`, `MH_R_Finger41`, `MH_R_ForearmUpper`, `MH_R_HandSide`, `MH_R_HeelFoot`, `MH_R_Hip`, `MH_R_HipFront`, `MH_R_HipSide`, `MH_R_HoodCollar1`, `MH_R_HumerusHead`, `MH_R_InnerElbow`, `MH_R_JawFlexIn`, `MH_R_JawFlexOut`, `MH_R_Knee`, `MH_R_KneeCrease`, `MH_R_KneeRear`, `MH_R_Latissimus`, `MH_R_OuterElbow`, `MH_R_Pec`, `MH_R_PecUpper`, `MH_R_SCM`, `MH_R_SCM_Target`, `MH_R_Sterno`, `MH_R_Teres`, `MH_R_Thigh`, `MH_R_Toe`, `MH_R_Trap`, `MH_R_TrapeziusLo`, `MH_R_Tricep`, `MH_R_TricepLower`, `MH_R_Wrist`, `MH_R_WristVolumeIn`, `MH_R_WristVolumeLow`, `MH_R_WristVolumeOut`, `MH_R_WristVolumeSide`, `MH_R_WristVolumeTop`, `MH_RibLo`, `MH_RibMid`, `MH_RibUpper`, `MH_Sternohyoid`, `MH_Sternum`, `MH_TrapRearUpper`, `MH_diaphragm`, `OH_EyelineDirection_01`, `OH_EyelineDirection_02`, `OH_FacingDir`, `OH_FocusDirection_01`, `OH_FocusDirection_02`, `OH_Head`, `OH_HipsDirection_01`, `OH_HipsDirection_02`, `OH_L_Arm_Twist`, `OH_L_Clavicle`, `OH_L_Foot`, `OH_L_Hand`, `OH_LookDir`, `OH_LookTarget`, `OH_LookTargetOrigin`, `OH_LookTargetReference`, `OH_Mover`, `OH_Neck`, `OH_Pelvis`, `OH_Pelvis_Recoil`, `OH_PrimaryAimDirection_01`, `OH_PrimaryAimDirection_02`, `OH_PromptAlign`, `OH_R_Arm_Twist`, `OH_R_Clavicle`, `OH_R_Foot`, `OH_R_Hand`, `OH_Root_IK`, `OH_SecondaryAimDirection_01`, `OH_SecondaryAimDirection_02`, `OH_SourcePoseDirection_01`, `OH_SourcePoseDirection_02`, `OH_Spine00`, `OH_Spine01`, `OH_TargetPoseDirection_01`, `OH_TargetPoseDirection_02`, `OH_TorsoDir`, `OH_TorsoDirection_01`, `OH_TorsoDirection_02`, `OH_UpperFixup`, `Ponytail_Root`, `RB_L_Hip`, `RB_L_Shoulder01`, `RB_L_Shoulder02`, `RB_L_Shoulder03`, `RB_L_Thigh01`, `RB_L_Thigh02`, `RB_L_Thigh03`, `RB_L_ThighRoll`, `RB_L_Wrist01`, `RB_L_Wrist02`, `RB_L_Wrist03`, `RB_R_Hip`, `RB_R_Shoulder01`, `RB_R_Shoulder02`, `RB_R_Shoulder03`, `RB_R_Thigh01`, `RB_R_Thigh02`, `RB_R_Thigh03`, `RB_R_ThighRoll`, `RB_R_Wrist01`, `RB_R_Wrist02`, `RB_R_Wrist03`, `SEC_L_Full_Breast`, `SEC_L_Mid_Breast`, `SEC_R_Full_Breast`, `SEC_R_Mid_Breast`, `Tuck_L_Tgt`, `Tuck_R_Tgt`, `WH_L_Hand`, `WH_R_Hand`, `Watch_Case`, `Watch_Root`, `XH_L_Hand00`, `XH_L_Hand01`, `XH_R_Hand00`, `XH_R_Hand01`, `XH_SecondarySurface`.

On a car: `CMN_suspension_hinge_lower_lf`, `CMN_suspension_hinge_lower_rf`, `Object182`, `Object183`, `Trans_Ext_Bonnet`, `Trans_Ext_Left`, `Trans_Ext_Right`, `archliner_lf`, `archliner_rf`, `body_storage`, `bodyshell`, `brake`, `brake_mover`, `brakedisc_guard_lf`, `brakedisc_guard_rf`, `brakedisc_lf`, `brakedisc_lr`, `brakedisc_rf`, `brakedisc_rr`, `brakelight_l`, `brakelight_r`, `bumper_f`, `bumper_r`, `caliper_lf`, `caliper_lr`, `caliper_rf`, `caliper_rr`, `camber_lf`, `camber_lr`, `camber_rf`, `camber_rr`, `cargo_volume`, `centerconsole`, `chassis_dummy`, `chassis_lowlod`, `dashglow`, `deform_skinbone_001`, `deform_skinbone_001_lf`, `deform_skinbone_001_lr`, `deform_skinbone_001_rf`, `deform_skinbone_001_rr`, `deform_skinbone_002`, `deform_skinbone_002_lf`, `deform_skinbone_002_lr`, `deform_skinbone_002_rf`, `deform_skinbone_002_rr`, `deform_skinbone_003`, `deform_skinbone_003_lf`, `deform_skinbone_003_lr`, `deform_skinbone_003_rf`, `deform_skinbone_003_rr`, `deform_skinbone_004`, `deform_skinbone_004_lf`, `deform_skinbone_004_lr`, `deform_skinbone_004_rf`, `deform_skinbone_004_rr`, `deform_skinbone_005`, `deform_skinbone_005_lf`, `deform_skinbone_005_lr`, `deform_skinbone_005_rf`, `deform_skinbone_005_rr`, `deform_skinbone_006`, `deform_skinbone_007`, `deform_skinbone_008`, `deform_skinbone_009`, `deform_skinbone_010`, `dials`, `doorcard_dside_f`, `doorcard_dside_r`, `doorcard_pside_f`, `doorcard_pside_r`, `drive_shaft_end_cap_lr`, `drive_shaft_end_cap_rr`, `driveshaft_lookat_lf`, `driveshaft_lookat_lr`, `driveshaft_lookat_rf`, `driveshaft_lookat_rr`, `driveshaft_r_rotation`, `driveshaft_target_lf`, `driveshaft_target_lr`, `driveshaft_target_rf`, `driveshaft_target_rr`, `foglight_lf`, `foglight_lf_glass`, `foglight_rf`, `foglight_rf_glass`, `fuel_cap`, `fuel_tank`, `gas`, `gas_mover`, `grill`, `handbrake`, `handbrake_mover`, `handle_dside_f`, `handle_dside_r`, `handle_pside_f`, `handle_pside_r`, `hub_lf`, `hub_lr`, `hub_rf`, `hub_rr`, `indicator_lf`, `indicator_lf1`, `indicator_lf1_glass`, `indicator_lf_glass`, `indicator_lr`, `indicator_rf`, `indicator_rf1`, `indicator_rf1_glass`, `indicator_rf_glass`, `indicator_rr`, `interior`, `interiorlight`, `interiorlight_glass`, `link_01_lookat_lr`, `link_01_lookat_rr`, `link_01_target_lr`, `link_01_target_rr`, `link_02_lookat_lr`, `link_02_lookat_rr`, `link_02_target_lr`, `link_02_target_rr`, `link_lwr_lookat_lf`, `link_lwr_lookat_lr`, `link_lwr_lookat_rf`, `link_lwr_lookat_rr`, `link_lwr_target_lf`, `link_lwr_target_lr`, `link_lwr_target_rf`, `link_lwr_target_rr`, `link_mid_lookat_lf`, `link_mid_lookat_lr`, `link_mid_lookat_rf`, `link_mid_lookat_rr`, `link_mid_target_lf`, `link_mid_target_lr`, `link_mid_target_rf`, `link_mid_target_rr`, `link_upr_lookat_lf`, `link_upr_lookat_lr`, `link_upr_lookat_rf`, `link_upr_lookat_rr`, `link_upr_target_lf`, `link_upr_target_lr`, `link_upr_target_rf`, `link_upr_target_rr`, `mirror`, `mirror_cable_l_lwr`, `mirror_cable_l_upr`, `mirror_cable_r_lwr`, `mirror_cable_r_upr`, `mirror_l`, `mirror_l_parent`, `mirror_mount`, `mirror_mover`, `mirror_r`, `mirror_r_parent`, `mirrorglass_l`, `mirrorglass_r`, `mod_attach_exhaust_lr`, `mod_attach_exhaust_rr`, `mod_plaque_attach`, `mod_seat_dside_f_attach`, `mod_seat_pside_f_attach`, `mod_shifter_head_attach`, `mod_spoiler_attach`, `mod_towingf_attach`, `mod_towingf_attach_mnt`, `mod_towingr_attach`, `mod_towingr_attach_mnt`, `neon_b`, `neon_f`, `neon_l`, `neon_r`, `overheat`, `overheat_2`, `platelight`, `pol_bullbar_1`, `pol_ext_5`, `pol_ext_6`, `pol_gunrack_01`, `pol_interior_dashcam`, `pol_interior_laptop`, `pol_interior_radar_1`, `pol_interior_radar_unit_1`, `pol_interior_radio_unit`, `pol_interior_shotgun`, `pol_plate_reader_1`, `pol_plate_reader_2`, `pol_plate_reader_3`, `pol_plate_reader_4`, `pol_roof_antenna_1`, `pol_roof_antenna_2`, `radiator`, `reversinglight_l`, `reversinglight_r`, `shifter_head`, `shock_01_female_lookat_lf`, `shock_01_female_lookat_lr`, `shock_01_female_lookat_rf`, `shock_01_female_lookat_rr`, `shock_01_female_target_lf`, `shock_01_female_target_lr`, `shock_01_female_target_rf`, `shock_01_female_target_rr`, `shock_01_male_lookat_lf`, `shock_01_male_lookat_lr`, `shock_01_male_lookat_rf`, `shock_01_male_lookat_rr`, `shock_01_male_target_lf`, `shock_01_male_target_lr`, `shock_01_male_target_rf`, `shock_01_male_target_rr`, `shock_02_female_lookat_lr`, `shock_02_female_lookat_rr`, `shock_02_female_target_lr`, `shock_02_female_target_rr`, `shock_02_male_lookat_lr`, `shock_02_male_lookat_rr`, `shock_02_male_target_lr`, `shock_02_male_target_rr`, `siren_ext1_bar2`, `siren_ext1_bar3`, `siren_grill_bar1`, `siren_grill_bar2`, `slipstream_l`, `slipstream_r`, `spacer_driveshaft_lf`, `spacer_driveshaft_lr`, `spacer_driveshaft_rf`, `spacer_driveshaft_rr`, `spacer_sus_lf`, `spacer_sus_lr`, `spacer_sus_rf`, `spacer_sus_rr`, `spacer_wheel_lf`, `spacer_wheel_lr`, `spacer_wheel_rf`, `spacer_wheel_rr`, `steer_male_lookat_lf`, `steer_male_lookat_rf`, `steer_male_target_lf`, `steer_male_target_rf`, `steer_parent`, `steer_rake_mover`, `steer_reach_mover`, `steeringcolumn`, `strut_female_lf`, `strut_female_mesh_lf`, `strut_female_mesh_rf`, `strut_female_rf`, `strut_female_target_lf`, `strut_female_target_rf`, `strut_male_lf`, `strut_male_mesh_lf`, `strut_male_mesh_rf`, `strut_male_rf`, `strut_male_target_lf`, `strut_male_target_rf`, `sunvisor_l`, `sunvisor_l_mover`, `sunvisor_r`, `sunvisor_r_mover`, `sus_air_large_frame_r`, `sus_air_std_lr`, `sus_air_std_rr`, `sus_dw_modern_car_lf`, `sus_dw_modern_car_rf`, `suspension_suv_air_subframe`, `wing_lf`, `wing_rf`, `wiper_arm_lf`, `wiper_arm_lf_mover`, `wiper_arm_lf_parent`, `wiper_arm_rf_mover`, `wiper_arm_rf_parent`, `wiper_blade_lf`, `wiper_blade_lf_mover`, `wiper_blade_lf_parent`, `wiper_blade_rf_mover`, `wiper_blade_rf_parent`.
