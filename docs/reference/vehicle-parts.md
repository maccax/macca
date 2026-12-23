# Parts of a vehicle

A vehicle is made of parts, one per category: its paint, its rims, its horn. The 187 categories below have a name, given to
[GetVehicleModsByCategory](natives/VEHICLE/GetVehicleModsByCategory.md) and [GetVehicleMod](natives/VEHICLE/GetVehicleMod.md). The others only have a number, which
[GetVehicleModCategories](natives/VEHICLE/GetVehicleModCategories.md) gives for the vehicle.

```lua
-- client: a red body, matt, on the car I drive
local car = GetVehiclePedIsUsing(PlayerPedId())
for _, paint in ipairs(GetVehicleModsByCategory(car, 'paint1_colour')) do
    local ok, red, green, blue = GetVehicleModColorComponents(paint)
    if ok and red > 150 and green < 40 and blue < 40 then
        SetVehicleMod(car, paint)
        break
    end
end
SetVehicleMod(car, 0x630AF3E6) -- the matt finish
```

- A part takes the place of the one in its category, one frame later. Ask for one part per category and per frame.
- Finishes of `paint1_type`: `0x11682522` metallic, `0xFB76CEB1` plain, `0x630AF3E6` matt, `0xE3F888F4` worn, `0xCF8F7112` brushed metal, `0xD7D4FABA` chrome.
- "Vehicles": how many of the 180 the game sells or lends have parts in this category.
- Some parts are sets: a workshop paint or a full kit fits several others at once, and does not read back in its own category.

## Paint and livery

| Category | What it changes | Vehicles |
|---|---|---|
| `dirt` | dirt | 178 |
| `livery` | livery | 180 |
| `livery_layer_2` | second layer of the livery | 180 |
| `manufacturer_paint` | the paints of the game's workshops: colour, pearl and finish at once | 180 |
| `manufacturer_paint_type` | finish of the workshops' paints | 180 |
| `manufacturer_trim_presets` | trim of the body | 161 |
| `paint1_colour` | first body colour | 180 |
| `paint1_premix` | first body colour, as a ready mix | 180 |
| `paint1_specular` | pearl of the first colour | 180 |
| `paint1_type` | finish of the first colour: metallic, matt, chrome... | 180 |
| `paint2_colour` | second body colour | 180 |
| `paint2_premix` | second body colour, as a ready mix | 180 |
| `paint2_specular` | pearl of the second colour | 180 |
| `paint2_type` | finish of the second colour | 180 |
| `paint3_colour` | third body colour | 180 |
| `paint3_premix` | third body colour, as a ready mix | 180 |
| `paint3_specular` | pearl of the third colour | 180 |
| `paint3_type` | finish of the third colour | 180 |
| `paint4_colour` | fourth body colour | 180 |
| `paint4_premix` | fourth body colour, as a ready mix | 180 |
| `paint4_specular` | pearl of the fourth colour | 180 |
| `paint4_type` | finish of the fourth colour | 180 |
| `wear` | wear | 180 |
| `wear_lock` | holds the wear | 180 |

## Wheels and brakes

| Category | What it changes | Vehicles |
|---|---|---|
| `brake_presets` | discs and calipers, as a set | 160 |
| `brakediscs` | brake discs | 160 |
| `brakediscs_rear` | rear brake discs | 160 |
| `brakes` | brakes | 79 |
| `caliper_front_angle` | angle of the front calipers | 158 |
| `caliper_rear_angle` | angle of the rear calipers | 159 |
| `calipers` | calipers | 160 |
| `calipers_front` | front calipers | 160 |
| `calipers_rear` | rear calipers | 160 |
| `calipers_sticker` | writing on the calipers | 160 |
| `manufacturer_wheel_colourway` | colours of the rims | 178 |
| `manufacturer_wheel_layouts` | layout of the colours of the rims | 178 |
| `manufacturer_wheel_paint_type` | finish of the rims | 178 |
| `rims` | rims | 180 |
| `rims_rear` | rear rims | 180 |
| `rims_stickers_centercap` | centre caps | 159 |
| `sprocket` | sprocket | 16 |
| `tyre_presets` | tyres, as a set | 178 |
| `tyre_presets_rear` | rear tyres, as a set | 166 |
| `tyres` | tyres | 180 |
| `tyres_performance` | grip of the tyres | 177 |
| `tyres_rear` | rear tyres | 180 |
| `tyres_sidewall_sticker` | writing on the tyres | 177 |
| `tyres_tread` | tread of the tyres | 180 |
| `tyres_tread_rear` | tread of the rear tyres | 180 |
| `tyres_tread_sticker` | sticker of the tread | 177 |
| `tyres_wall` | side of the tyres | 180 |
| `tyres_wall_rear` | side of the rear tyres | 180 |
| `wheel_camber` | camber | 160 |
| `wheel_camber_front` | camber of the front wheels | 160 |
| `wheel_camber_rear` | camber of the rear wheels | 160 |
| `wheel_rim_offset` | offset of the rims | 133 |
| `wheel_rim_offset_front` | offset of the front rims | 159 |
| `wheel_rim_offset_rear` | offset of the rear rims | 159 |
| `wheel_rim_size` | size of the rims | 179 |
| `wheel_rim_size_front` | size of the front rims | 177 |
| `wheel_rim_size_rear` | size of the rear rims | 177 |
| `wheel_size` | size and width of the wheels | 160 |
| `wheel_size_front` | size of the front wheels | 160 |
| `wheel_size_rear` | size of the rear wheels | 160 |
| `wheel_spacing` | spacing of the wheels | 160 |
| `wheel_spacing_front` | spacing of the front wheels | 160 |
| `wheel_spacing_rear` | spacing of the rear wheels | 160 |
| `wheel_width` | width of the wheels | 178 |
| `wheel_width_front` | width of the front wheels | 178 |
| `wheel_width_rear` | width of the rear wheels | 178 |
| `wheels` | wheels | 162 |

## Engine and handling

| Category | What it changes | Vehicles |
|---|---|---|
| `aero` | downforce | 13 |
| `boost` | nitrous | 177 |
| `drive` | drive: front, rear, all wheels | 156 |
| `engine` | engine | 175 |
| `exhaust` | exhaust | 144 |
| `exhaust_vfx` | flames of the exhaust | 175 |
| `fuel_tank` | fuel tank | 16 |
| `handling` | handling | 180 |
| `induction` | turbo, supercharger | 164 |
| `intakes` | intakes | 166 |
| `manufacturer_engine_layout` | layout of the engine | 156 |
| `manufacturer_suspension_layout` | layout of the suspension | 156 |
| `power_mod_exhaust` | power and weight of the exhaust | 175 |
| `race_prep` | suspension kits | 173 |
| `spec_level` | level of the car | 180 |
| `steerrack` | steering angle | 25 |
| `suspension` | suspension | 159 |
| `suspension_front` | front suspension | 159 |
| `suspension_rear` | rear suspension | 159 |
| `transmission` | transmission | 166 |
| `weight` | weight | 22 |

## Lights and windows

| Category | What it changes | Vehicles |
|---|---|---|
| `headlights` | headlight covers | 1 |
| `light_tint_front` | colour of the headlights | 174 |
| `light_tint_rear` | colour of the rear lights | 156 |
| `lightmod_neonlight_front` | neons under the front | 157 |
| `lights_rims` | lights in the rims | 157 |
| `lights_rims_rear` | lights in the rear rims | 155 |
| `lights_roof` | lights on the roof | 113 |
| `manufacturer_window_tints` | tint of the windows | 174 |
| `plate_front` | front plate | 159 |
| `plate_text` | text of the plate | 178 |
| `plate_text_control` | text of the plate, set by the recipe | 177 |
| `searchlight` | searchlight | 2 |
| `siren_sfx` | sound of the siren | 4 |
| `sirens_ext` | sirens outside | 2 |
| `sirens_interior` | sirens inside | 2 |
| `window_tint_f_windows` | tint of the front windows | 154 |
| `window_tint_f_windscreen` | tint of the windscreen | 169 |
| `window_tint_r_windows` | tint of the side windows at the back | 143 |
| `window_tint_r_windscreen` | tint of the rear window | 153 |
| `window_tints_layouts` | layout of the tints | 174 |
| `window_tints_tint1` | first tint of the windows | 174 |
| `window_tints_tint2` | second tint of the windows | 174 |
| `window_tints_tint3` | third tint of the windows | 174 |
| `windows` | windows | 146 |

## Stickers and badges

| Category | What it changes | Vehicles |
|---|---|---|
| `badges` | badges | 180 |
| `badges_sticker` | badges, as stickers | 180 |
| `sign_colour_override` | colour of the sign | 3 |
| `sign_emg_number` | number of an emergency vehicle | 2 |
| `sticker` | sticker | 7 |
| `stickerpack_override` | the pack of stickers | 177 |
| `stickers_dealership_fwin_banner` | banner of a dealer | 159 |
| `stickers_dealership_fwin_price` | price of a dealer | 159 |
| `stickers_dealership_fwin_right` | sticker of a dealer | 159 |
| `stickers_headlight` | stickers of the headlights | 180 |
| `stickers_windscreen_front` | stickers of the windscreen | 166 |
| `stickers_windscreen_rear` | stickers of the rear window | 180 |
| `stickers_windscreen_sunstrip` | sun strip | 159 |
| `stickers_windscreen_x_rear_1_pickup` | height of the sticker on the rear window (pickup) | 178 |
| `stickers_windscreen_x_rear_2_small` | height of the sticker on the rear window (small) | 178 |
| `stickers_windscreen_x_rear_3_medium` | height of the sticker on the rear window (medium) | 178 |
| `stickers_windscreen_x_rear_4_large` | height of the sticker on the rear window (large) | 178 |
| `stickers_windscreen_x_rear_5_full` | height of the sticker on the rear window (full) | 178 |

## Interior

| Category | What it changes | Vehicles |
|---|---|---|
| `alarm` | alarm | 180 |
| `doorcard` | door panel | 1 |
| `horn` | horn | 3 |
| `interior` | interior | 10 |
| `interior_accessories` | accessories of the interior | 8 |
| `manufacturer_interior_colourway` | colours of the upholstery | 165 |
| `manufacturer_interior_layout_full` | whole interior | 174 |
| `plaques` | plaques | 154 |
| `propset_interior` | things left inside | 158 |
| `propset_interior_door` | things left in the doors | 154 |
| `radio` | radio | 47 |
| `seats` | seats | 172 |
| `speakers` | speakers | 154 |
| `steering` | steering wheel | 155 |

## Bodywork

| Category | What it changes | Vehicles |
|---|---|---|
| `aerials` | aerials | 81 |
| `animscript_boat_radar` | radar of a boat | 3 |
| `body_kit` | full body kits | 162 |
| `bonnet` | bonnet | 157 |
| `boot` | boot | 157 |
| `bullbars` | bull bars | 27 |
| `bumper_f` | front bumper | 159 |
| `bumper_f_canards` | canards of the front bumper | 52 |
| `bumper_r` | rear bumper | 157 |
| `cargo` | cargo | 153 |
| `chassis` | chassis | 180 |
| `curbfeelers` | curb feelers | 16 |
| `diffuser` | diffuser | 66 |
| `doors_front` | front doors | 157 |
| `doors_rear` | rear doors | 155 |
| `flag` | flag | 1 |
| `grill` | grille | 157 |
| `kits` | full kits | 5 |
| `manufacturer_bodywork_layout` | layout of the bodywork | 159 |
| `manufacturer_chassis_layout` | layout of the chassis | 157 |
| `probuild_presets` | builds of the workshops | 175 |
| `propset_exterior` | things left outside | 156 |
| `rental` | rental | 1 |
| `roof` | roof | 25 |
| `roof_attachments` | on the roof | 116 |
| `skidplate` | skid plate | 20 |
| `skirts` | side skirts | 9 |
| `snorkel` | snorkel | 22 |
| `splitter` | splitter | 83 |
| `spoiler` | spoiler | 87 |
| `towhook` | tow hook that pulls | 23 |
| `towing` | rear tow hook | 106 |
| `towing_front` | front tow hook | 51 |
| `tracker` | tracker | 180 |
| `truckbed` | truck bed | 23 |
| `vehicle_tags_partner` | how the partner speaks of it | 180 |
| `wing_l` | left wing | 157 |
| `wing_r` | right wing | 157 |
| `wings` | wings | 1 |
