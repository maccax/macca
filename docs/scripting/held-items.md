# Objects in the hand

A character takes a real object of the game in the hand and uses it: they drink a can, bite into a taco, smoke a cigar, look at a phone, throw banknotes, read a book. The game plays the animations, puts
the object in the hand and takes it away at the end. You only name the movements.

```lua
-- client.lua
CreateThread(function()
    local me = PlayerPedId()
    TaskItemInteraction(me, { move = 'drink_can_male_base' })
    Wait(3000)
    SetItemInteractionState(me, 'drink_can_male_drink_a') -- a sip, then back to holding it
    Wait(5000)
    SetItemInteractionState(me, 'drink_can_male_finish')  -- the last one, and the can is thrown away
end)
```

1. **Start with the first movement**: [`TaskItemInteraction`](../reference/natives/TASK/TaskItemInteraction.md) with its name. The game puts its own object in the hand half a second later, and the second one when
   there are two: a spoon with the bowl, a lime with the tequila. A lighter comes later, with the movement that lights up.
2. **Go from one to the next** with [`SetItemInteractionState`](../reference/natives/TASK/SetItemInteractionState.md). After a sip, a bite or a drag, the character goes back to holding the object by themselves.
3. **End it** with the movement whose name ends in `_finish`, `_discard`, `_putaway` or `_putdown`, or with `ClearPedTasks(ped)`.

It works on the player and on the characters your scripts create. The names below are those of the game; a name that is not known yet is given as a number, which works the same.

**To choose the object yourself**, add `model`: `{ move = 'drink_can_male_base', model = 'prop_am_drinkable_ecola_can_01a_open' }`. Take one made for that hand, like those of the column "Another that fits": the
others go through the fingers. Where the table says **give `model`**, the game has no object of its own and the hand stays empty without it.

`TaskItemInteraction` returns true when the game takes the order, not when the object is there. To be sure, look half a second later: `GetItemInteractionEntityFromPed(ped, 0)` gives the object in the hand, or 0.

## To drink

| What | The game gives | Another that fits | First movement | Then |
|---|---|---|---|---|
| Bottle of beer | `prop_am_beer_barracho_bottle_01a` | `prop_am_drinkable_logger_bottle_01a_open` | `drink_bottle_male_base` | `drink_bottle_pickup`, `drink_bottle_male_drink_a`, `drink_bottle_male_chug_a`, `drink_bottle_male_chug_b`, `drink_bottle_male_chug_c`, `drink_bottle_male_discard` |
| Bottle of water or soda | `prop_am_water_raine_bottle_01a` | `prop_am_drinkable_raine_bottle_01a_open` | `drink_waterbottle_male_base` | `drink_waterbottle_pickup`, `drink_waterbottle_male_drink_a`, `drink_waterbottle_male_chug_a`, `drink_waterbottle_male_chug_b`, `drink_waterbottle_male_chug_c`, `drink_waterbottle_male_finish`, `drink_waterbottle_male_discard` |
| Large bottle | `prop_am_wine_chateau_bottle_01a` | `prop_am_drinkable_macbeth_bottle_01a` | `drink_bottlelarge_base` | `drink_bottlelarge_intro`, `drink_bottlelarge_sip`, `drink_bottlelarge_chug_a`, `drink_bottlelarge_chug_b`, `drink_bottlelarge_chug_c`, `drink_bottlelarge_finish`, `drink_bottlelarge_discard` |
| Small coffee | `prop_am_drink_cafecito_01a` | `prop_am_drinkable_cafecito_01a` | `drink_cafecito_base` | `drink_cafecito_pickup`, `drink_cafecito_male_drink_a`, `drink_cafecito_male_discard` |
| Can | `prop_am_beer_pindayho_can_02a` | `prop_am_drinkable_ecola_can_01a_open` | `drink_can_male_base` | `drink_can_pickup`, `drink_can_male_drink_a`, `drink_can_male_chug_a`, `drink_can_male_chug_b`, `drink_can_male_chug_c`, `drink_can_male_finish`, `drink_can_male_crumple` |
| Bottle of champagne | `prop_am_champagne_bleuterd_bottle_01d` | `prop_am_drinkable_kunzite_bottle_open` | `drink_champagnebottle_male_base` | `drink_champagnebottle_male_drink_intro_1h`, `drink_champagnebottle_male_drink_a`, `drink_champagnebottle_male_chug_a`, `drink_champagnebottle_male_chug_b`, `drink_champagnebottle_male_chug_c`, `drink_champagnebottle_male_finish`, `drink_champagnebottle_male_crumple` |
| Cocktail | `prop_am_drink_cocktail_01a` | `prop_am_drinkable_cocktail_martini_01a` | `drink_cocktailglass_base` | `drink_cocktailglass_pickup`, `drink_cocktailglass_drink_a`, `drink_cocktailglass_chug_a`, `drink_cocktailglass_chug_b`, `drink_cocktailglass_chug_c`, `drink_cocktailglass_finish`, `drink_cocktailglass_discard` |
| Takeaway coffee | `prop_am_drink_coffee_01a` | `prop_am_drinkable_coffee_cup_01a` | `drink_coffeetogocup_base` | `drink_coffeetogocup_pickup`, `drink_coffeetogocup_sip`, `drink_coffeetogocup_chug_a`, `drink_coffeetogocup_chug_b`, `drink_coffeetogocup_chug_c`, `drink_coffeetogocup_finish_wipe`, `drink_coffeetogocup_finish`, `drink_coffeetogocup_discard` |
| Mug | `prop_am_drinkable_coffee_mug_01a` |  | `drink_coffeemug_base` |  |
| Fast-food cup | `prop_am_drinkable_soda_burgers_cup_01a` |  | `drink_fastfoodcup_base` | `drink_fastfoodcup_pickup`, `drink_fastfoodcup_sip`, `drink_fastfoodcup_chug`, `drink_fastfoodcup_finish`, `drink_fastfoodcup_discard` |
| Glass | `prop_am_glass_01b` | `prop_am_drinkable_whiskey_glass_high_01a` | `drink_glass_rh_base` | `drink_glass_pickup`, `drink_glass_rh_male_drink_sip`, `drink_glass_rh_chug_a`, `drink_glass_rh_chug_b`, `drink_glass_rh_chug_c`, `drink_glass_rh_male_finish`, `drink_glass_discard` |
| Shot | `prop_am_glass_shot_01a` | `prop_am_drinkable_glass_shot_01a` | `drink_shotglass_base` | `drink_shotglass_pickup`, `drink_shotglass_discard` |
| Shot of tequila | `prop_am_glass_shot_01a` and `prop_am_lime_01c` | `prop_am_drink_shot_tequila_01a` | `drink_tequila_base` | `drink_tequila_pickup`, `drink_tequila_chug_a`, `drink_tequila_chug_a_1h`, `drink_tequila_discard` |
| Travel mug | `prop_am_cup_travel_02a` |  | `drink_travelmug_base` | `drink_travelmug_sip`, `drink_travelmug_chug`, `drink_travelmug_finish`, `drink_travelmug_discard` |
| Tumbler with a straw | `prop_am_glass_tumbler_01a` | `prop_am_drinkable_tumbler_01a` | `drink_tumblerstraw_base` | `drink_tumblerstraw_pickup`, `drink_tumblerstraw_swirl_sip`, `drink_tumblerstraw_chug_1h`, `drink_tumblerstraw_chug_2h`, `drink_tumblerstraw_finish_chug`, `drink_tumblerstraw_idle_a`, `drink_tumblerstraw_finish`, `drink_tumblerstraw_discard` |
| Glass of wine | `prop_am_drink_wine_01a` | `prop_am_drinkable_wine_glass_01a` | `drink_wine_base` | `drink_wine_pickup`, `drink_wine_sip`, `drink_wine_chug_a`, `drink_wine_chug_b`, `drink_wine_chug_c`, `drink_wine_discard` |

## To eat

| What | The game gives | Another that fits | First movement | Then |
|---|---|---|---|---|
| Apple | `prop_am_eat_apple_01a` |  | `eat_multibite_smallwcore_base` | `eat_multibite_smallwcore_pickup`, `eat_multibite_smallwcore_chug_a`, `eat_multibite_smallwcore_chug_b`, `eat_multibite_smallwcore_chug_c`, `eat_multibite_smallwcore_bite_a`, `eat_multibite_smallwcore_bite_b`, `eat_multibite_smallwcore_bite_c` |
| Bag of crisps | `prop_am_snack_chips_quads_bag_01a_open` and `prop_am_food_crisp_pile_01a` | `prop_am_eat_chips_quads_01a_open` | `eat_bag_base` | `eat_bag_pickup`, `eat_bag_1h_chug_a`, `eat_bag_1h_chug_b`, `eat_bag_1h_chug_c`, `eat_bag_2h_eat_a`, `eat_bag_2h_eat_b`, `eat_bag_crumple` |
| Snack bar | `prop_am_eat_meteorite_01a` | `prop_am_eat_proteinbar_throb_01a` | `eat_multibite_bar_base` | `eat_multibite_bar_intro`, `eat_multibite_bar_chug_a`, `eat_multibite_bar_chug_b`, `eat_multibite_bar_chug_a_outro`, `eat_multibite_bar_eat_a`, `eat_multibite_bar_eat_b`, `eat_multibite_bar_eat_c` |
| Cup of peanuts | `prop_am_cup_peanut_01a` | `prop_am_eat_peanut_cup_01a` | `eat_multibite_boiledpeanuts_base` | `eat_multibite_boiledpeanuts_pickup`, `eat_multibite_boiledpeanuts_1h_chug_a`, `eat_multibite_boiledpeanuts_1h_chug_b`, `eat_multibite_boiledpeanuts_1h_chug_c`, `eat_multibite_boiledpeanuts_discard` |
| Bowl | `prop_am_bowl_03a` and `prop_am_cutlery_teaspoon_01a` |  | `eat_bowl_base` | `eat_bowl_chug_a`, `eat_bowl_chug_b`, `eat_bowl_chug_c`, `eat_bowl_discard` |
| Doughnut | `prop_am_eat_donut_01a` |  | `eat_multibite_donut_base` | `eat_multibite_donut_pickup`, `eat_multibite_donut_chug_a`, `eat_multibite_donut_chug_b`, `eat_multibite_donut_chug_c`, `eat_donut_male_bite_a`, `eat_donut_male_bite_b`, `eat_multibite_donut_discard` |
| Hot dog | `prop_am_food_hotdog_01a` | `prop_am_eat_hotdog_01a` | `eat_multibite_elongated_base` | `eat_multibite_elongated_pickup`, `eat_multibite_elongated_chug_a_1h`, `eat_multibite_elongated_chug_b_1h`, `eat_multibite_elongated_chug_c_1h`, `eat_multibite_elongated_discard`, `eat_multibite_elongated_bite_a_1h`, `eat_multibite_elongated_bite_b_1h` |
| Empanada | `prop_am_eat_patties_01a` | `prop_am_eat_empanada_01a` | `eat_multibite_empanada_base` | `eat_multibite_empanada_pickup`, `eat_multibite_empanada_chug_a`, `eat_multibite_empanada_chug_b`, `eat_multibite_empanada_chug_c`, `eat_empanada_bite_a`, `eat_empanada_bite_b`, `eat_multibite_empanada_discard` |
| Ice cream cone | `prop_am_eat_icecream_cone_01a` |  | `eat_icecreamcone_base` | `eat_icecreamcone_pickup`, `eat_icecreamcone_chug_a`, `eat_icecreamcone_chug_b`, `eat_icecreamcone_chug_c`, `eat_icecreamcone_bite_a`, `eat_icecreamcone_bite_b`, `eat_icecreamcone_bite_c`, `eat_icecreamcone_discard` |
| Giant strawberry | `prop_am_eat_strawberry_mutant_01a` |  | `eat_mutantstrawberry_base` | `eat_mutantstrawberry_chug_a`, `eat_mutantstrawberry_discard` |
| Slice of pizza | `prop_am_eat_pizza_slice_01a` |  | `eat_multibite_pizza_base` | `eat_multibite_pizza_pickup`, `eat_multibite_pizza_chug_a_1h`, `eat_multibite_pizza_chug_b_1h`, `eat_multibite_pizza_chug_c_1h`, `eat_multibite_pizza_bite_a_1h`, `eat_multibite_pizza_bite_b_1h`, `eat_multibite_pizza_1h_discard` |
| Burger or sandwich | `prop_am_eat_burger_bigball_vegan_01a` | `prop_am_eat_burger_01a` | `eat_multibite_sandwich_base` | `eat_multibite_sandwich_pickup`, `eat_multibite_sandwich_1h_chug_a`, `eat_multibite_sandwich_1h_chug_b`, `eat_multibite_sandwich_1h_chug_c`, `eat_multibite_sandwich_discard`, `eat_multibite_sandwich_1h_bite_a`, `eat_multibite_sandwich_1h_bite_b` |
| Square sandwich | `prop_am_food_sandwich_hamcheese_01a` |  | `eat_multibite_sandwich_square_base` | `eat_multibite_sandwich_square_1h_chug_a`, `eat_multibite_sandwich_square_1h_chug_b`, `eat_multibite_sandwich_square_1h_chug_c`, `eat_multibite_sandwich_square_discard`, `eat_multibite_sandwich_square_1h_bite_a`, `eat_multibite_sandwich_square_1h_bite_b` |
| Long sandwich | `prop_am_eat_sandwich_sub_cuban_01a` | `prop_am_eat_sandwich_sub_01a` | `eat_multibite_sandwich_sub_base` | `eat_multibite_sandwich_sub_pickup`, `eat_multibite_sandwich_sub_1h_chug_a`, `eat_multibite_sandwich_sub_1h_chug_b`, `eat_multibite_sandwich_sub_1h_chug_c`, `eat_multibite_sandwich_sub_discard` |
| Taco | `prop_am_eat_taco_01a` |  | `eat_multibite_taco_base` | `eat_multibite_taco_pickup`, `eat_multibite_taco_chug_a_1h`, `eat_multibite_taco_chug_a_2h`, `eat_multibite_taco_chug_b_1h`, `eat_multibite_taco_discard`, `eat_multibite_taco_bite_a_1h`, `eat_multibite_taco_bite_a_2h` |

## To smoke

| What | The game gives | Another that fits | First movement | Then |
|---|---|---|---|---|
| Cigar | `prop_am_ped_cigar_01a` and, with `smoke_cigar_intro`, `prop_am_lighter_01a` |  | `smoke_cigar_base` | `smoke_cigar_intro`, `smoke_cigar_chug`, `smoke_cigar_drag_a`, `smoke_cigar_drag_b`, `smoke_cigar_drag_c`, `smoke_cigar_finish`, `smoke_cigar_discard` |
| Cigarette | `prop_am_cigarette_01a` and, with `smoke_rh_cigarette_overhandgrip_intro`, `prop_am_cigarette_packet_open_01a` and `prop_am_lighter_01a` |  | `smoke_rh_cigarette_overhandgrip_base` | `smoke_rh_cigarette_overhandgrip_intro`, `smoke_rh_cigarette_overhandgrip_chug_a`, `smoke_rh_cigarette_overhandgrip_chug_b`, `smoke_rh_cigarette_overhandgrip_chug_c`, `smoke_rh_cigarette_overhandgrip_drag_1`, `smoke_rh_cigarette_overhandgrip_drag_2`, `smoke_rh_cigarette_overhandgrip_drag_3`, `smoke_rh_cigarette_overhandgrip_ash_1`, `smoke_rh_cigarette_overhandgrip_finish`, `smoke_rh_cigarette_overhandgrip_discard` |
| Electronic cigarette | `prop_am_vape_01b` |  | `smoke_ecig_base` | `smoke_ecig_intro`, `smoke_ecig_pull`, `smoke_ecig_smoke_a`, `smoke_ecig_putaway` |
| Rolled cigarette | `prop_am_joint_01a` |  | `smoke_rh_joint_base` | `smoke_joint_chug_a`, `smoke_joint_chug_b`, `smoke_joint_chug_c`, `smoke_joint_drag_a`, `smoke_joint_drag_b`, `smoke_joint_drag_c`, `smoke_joint_discard` |
| Large electronic cigarette | `prop_am_vape_02a` |  | `smoke_vapemod_base` | `smoke_vapemod_intro`, `smoke_vapemod_pull`, `smoke_vapemod_smoke_a`, `smoke_vapemod_putaway` |

## Phones

| What | The game gives | Another that fits | First movement | Then |
|---|---|---|---|---|
| Phone in hand | `prop_am_smartphone_04a` | `prop_am_smartphone_01a` | `cellphone_rh_portrait_generic_base` | `cellphone_rh_portrait_generic_pullout`, `cellphone_rh_portrait_generic_putaway` |
| Phone call | `prop_am_smartphone_06a` | `prop_am_smartphone_01a` | `cellphone_rh_voicecall_base` | `cellphone_rh_voicecall_putaway` |
| Phone held sideways | `prop_am_smartphone_01a` |  | `cellphone_rh_landscape_generic_base` | `cellphone_rh_landscape_generic_putaway` |
| Taking a photo with a phone | `prop_am_smartphone_06a` | `prop_am_smartphone_01a` | `cellphone_rh_landscape_camera_base` | `cellphone_rh_landscape_camera_putaway` |
| Selfie | `prop_am_smartphone_03a` | `prop_am_smartphone_01a` | `cellphone_rh_portrait_camera_base` | `cellphone_rh_portrait_camera_putaway` |
| Phone down at one's side | `prop_am_smartphone_01a` |  | `cellphone_rh_heldatside_base` | `cellphone_rh_heldatside_pullout`, `cellphone_rh_heldatside_putaway` |
| Typing on a phone | `prop_am_smartphone_04a` | `prop_am_smartphone_01a` | `cellphone_rh_portrait_generic_base` | `cellphone_rh_portrait_generic_pullout`, `cellphone_rh_portrait_generic_putaway` |

## To look at

| What | The game gives | Another that fits | First movement | Then |
|---|---|---|---|---|
| Small bag | `prop_am_drugs_bag_crystals_01a` |  | `0x9071db22` |  |
| Baseball cap | `prop_am_hat_sport_01a` | `gmt_acc_hat_cap_curved_01a` | `inspection_clothing_ballcap_front_base_1h` | `inspection_clothing_ballcap_flip_to_back_1h`, `inspection_clothing_ballcap_flip_to_front_1h`, `inspection_clothing_ballcap_putaway_1h` |
| Book | **give `model`** | `prop_am_read_book_law_01a` | `inspection_documents_book_front_base_closed_1h` | `inspection_documents_book_pickup_1h`, `inspection_documents_book_open_2h`, `inspection_documents_book_putdown_1h` |
| Pill bottle | `prop_am_drugs_bottle_crystals_01a` | `prop_am_com_pills_bottle_02a` | `0x5b93b46b` |  |
| Message found in a bottle | `prop_am_excon_bottle_note_01a` |  | `inspection_documents_bottlenote_front_base_1h` | `inspection_documents_bottlenote_intro_1h`, `inspection_documents_bottlenote_outro_1h` |
| Cap held in both hands | `prop_am_ped_cap_donnie_01a` |  | `0x70014f48` |  |
| Card or licence | `prop_am_ped_id_driver_01a` |  | `inspection_documents_card_landscape_rh_front_base_2h` | `inspection_documents_card_landscape_rh_pullout_1h`, `inspection_documents_card_landscape_rh_putaway_1h` |
| Collectible card | `prop_am_card_flam_woodsworth_reg_01a` | `prop_am_card_eduni_mri_orange_01a` | `0x617fdcb6` |  |
| Envelope of cash | `prop_am_com_cash_envelope_open_01a` |  | `inspection_documents_cash_envelope_rh_front_base` | `inspection_documents_cash_envelope_rh_pullout`, `inspection_documents_cash_envelope_rh_putaway` |
| Looking at a phone | `prop_am_smartphone_04a` |  | `inspection_cellphone_portrait_base` | `inspection_cellphone_portrait_pickup`, `inspection_cellphone_portrait_putdown` |
| Clipboard | `prop_am_excon_clipboard_wf_01a` | `prop_am_ped_clipboard_01a` | `inspection_documents_clipboard_rh_front_base_1h` | `inspection_documents_clipboard_rh_intro_1h`, `inspection_documents_clipboard_rh_outro_1h` |
| Comic book | `prop_am_read_comic_01a` | `prop_am_read_comic_02a` | `inspection_documents_comicbook_front_base_open_2h_a` | `inspection_documents_comicbook_pickup_2h`, `inspection_documents_comicbook_open_2h`, `inspection_documents_comicbook_putdown_2h` |
| Folder | `prop_am_excon_photo_bwp_dossier_01a` | `prop_am_cs_folder_parole_01a` | `inspection_documents_dossier_front_base_open_2h_b` | `inspection_documents_dossier_pickup_2h`, `inspection_documents_dossier_open_2h`, `inspection_documents_dossier_putdown_2h` |
| Figurine | `prop_am_ld_mission_figurine_01a` |  | `inspection_misc_figurine_front_base` | `inspection_misc_figurine_pickup`, `inspection_misc_figurine_putaway` |
| Hard drive | `prop_am_harddrive_01a` |  | `inspection_misc_harddrive_front_base` | `inspection_misc_harddrive_pullout`, `inspection_misc_harddrive_putaway` |
| Knife | `w_me_knife_03` | `prop_am_knife_chef_01a` | `inspection_misc_knife_front_base_1h` | `inspection_misc_knife_putaway_1h` |
| Leaflet | **give `model`** | `prop_am_read_leaflet_golf_kg_01a` | `inspection_documents_leaflet_base_front_1h` | `inspection_documents_leaflet_pickup`, `inspection_documents_leaflet_flip_to_back_1h`, `inspection_documents_leaflet_flip_to_front_1h`, `inspection_documents_leaflet_putdown_1h` |
| Letter | `prop_am_ld_mission_letter_01a` |  | `inspection_documents_letters_front_base_a` | `inspection_documents_letters_putdown_a` |
| Number plate | `prop_am_licenceplate_01a` | `prop_am_vehdis_mt_licenseplate_01a` | `inspection_documents_licenseplate_rh_front_base` | `inspection_documents_licenseplate_rh_pullout`, `inspection_documents_licenseplate_rh_putaway` |
| Magazine | **give `model`** | `prop_am_read_magazine_driveshaft_01a` | `inspection_documents_magazine_front_base_closed_1h` | `inspection_documents_magazine_pickup_1h`, `inspection_documents_magazine_open_2h`, `inspection_documents_magazine_putdown_1h` |
| Notepad | `prop_am_excon_notepad_doodle_01a` | `prop_am_notepad_01a` | `inspection_documents_notepad_front_base` | `inspection_documents_notepad_pickup`, `inspection_documents_notepad_putdown` |
| Brochure | `prop_am_read_pamphlet_raceway_01a` |  | `inspection_documents_pamphlet_front_base_open_2h` | `inspection_documents_pamphlet_pickup_2h`, `inspection_documents_pamphlet_close_to_back_2h`, `inspection_documents_pamphlet_open_2h`, `inspection_documents_pamphlet_putdown_2h` |
| Photo | `prop_am_ld_photo_victim_01a` | `prop_am_cs_photo_jeffscamper_01a` | `inspection_documents_photo_4x6_rh_front_base` | `inspection_documents_photo_4x6_rh_pullout`, `inspection_documents_photo_4x6_rh_putaway` |
| Framed photo | `prop_am_excon_photo_bwp_spy_01a` |  | `0xf9097b5e` |  |
| Stack of photos | `prop_am_stack_pictures_01a` |  | `inspection_documents_picturestack_front_base_a` | `inspection_documents_picturestack_pickup`, `inspection_documents_picturestack_flip_to_back_a`, `inspection_documents_picturestack_flip_to_front_a`, `inspection_documents_picturestack_putdown` |
| Receipt | `prop_am_ld_missingperson_receipt_01a` | `prop_am_cs_receipt_cafe_01a` | `inspection_documents_receipt_front_base_1h` | `inspection_documents_receipt_pullout`, `inspection_documents_receipt_putaway` |
| Revolver | `w_rv_hawklittle_01` |  | `inspection_weapons_revolver_front_base_1h` | `inspection_weapons_revolver_pickup_cut_1h`, `inspection_weapons_revolver_flip_to_back_1h`, `inspection_weapons_revolver_flip_to_front_1h`, `inspection_weapons_revolver_putaway_back_1h` |
| Delivery note | `prop_am_ld_robveh_note_shipping_01a` |  | `inspection_documents_shippingnote_front_base_1h` | `inspection_documents_shippingnote_pickup_cut_1h`, `inspection_documents_shippingnote_putdown_1h` |
| Lock-pick gun | `prop_am_tool_lock_gun_01a` |  | `inspection_misc_snapgun_front_base_1h` | `inspection_misc_snapgun_pickup_cut_1h`, `inspection_misc_snapgun_flip_to_back_1h`, `inspection_misc_snapgun_flip_to_front_1h`, `inspection_misc_snapgun_putaway_back_1h` |
| Sunglasses | **give `model`** | `prop_am_ped_sunglasses_02a` | `inspection_clothing_sunglasses_front_base_open` | `inspection_clothing_sunglasses_pickup_cut`, `inspection_clothing_sunglasses_flip_to_back_open`, `inspection_clothing_sunglasses_flip_to_front_open`, `inspection_clothing_sunglasses_back_open` |
| Trophy | `prop_am_excon_trophy_wifa_01a` |  | `inspection_misc_trophy_front_base` | `inspection_misc_trophy_pickup`, `inspection_misc_trophy_putaway` |

## Money, keys, radio

| What | The game gives | Another that fits | First movement | Then |
|---|---|---|---|---|
| Car key | `prop_am_keys_car_01a` |  | `misc_fob_base` | `misc_fob_intro`, `misc_fob_putaway` |
| Wad of notes | `prop_am_com_cash_bundle_01e` |  | `misc_moneystack_base` | `misc_moneystack_intro`, `misc_moneystack_chug`, `misc_moneystack_chug_ai`, `misc_moneystack_chug_loop_1h`, `misc_moneystack_finish`, `misc_moneystack_putaway`, `misc_moneystack_throw_touchpad` |
| Walkie-talkie | `prop_am_walkie_talkie_01a` |  | `walkietalkie_1h_base` | `walkietalkie_1h_intro`, `walkietalkie_1h_putaway` |

## One movement, and it is over

These have no first movement: give this one to `TaskItemInteraction`, and it ends by itself.

| What | The game gives | Another that fits | Movement |
|---|---|---|---|
| Adrenaline pen | **give `model`** | `prop_am_pen_injector_02a` | `inject_adrenaline_male_quick` |
| First-aid kit | `prop_am_ped_trauma_kit_bandage_01a` |  | `medkit_combat_male` |
| Pills | `prop_am_com_pills_bottle_02a` |  | `take_pills_male_slow` |
| Powder | `prop_am_coke_bullet_01a` and `prop_am_coke_line_01a` |  | `take_powder` |

## The ones that leave the hand empty

The game has the animations, but `TaskItemInteraction` puts nothing in the hand, even with a `model`: a long drink, food on a stick, looking at a painting, the police radio, smelling salts, chewing tobacco, putting on a cap, putting on sunglasses. To show one of these, play its clip with [`PlayEntityScriptedAnim`](../reference/natives/TASK/PlayEntityScriptedAnim.md) and attach the object to the hand.
