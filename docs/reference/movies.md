# Movies of the game

The 796 movies of the game, by the name that [SetBinkMovie](natives/GRAPHICS/SetBinkMovie.md) takes: 6 hours of television, adverts, arcade games and videos of the phone. Draw one on the screen with [DrawRectRt](natives/DRAW/DrawRectRt.md).
The game has room for eight at a time. The size is the one of the picture: keep its shape, or it looks stretched. Those without a sound are silent.

```lua
-- client: ten seconds of a sunset over the swamp, in the middle of the screen
CreateThread(function()
    local movie = SetBinkMovie('TV/INFO_SWMP')
    if movie == -1 then return end
    local start = GetGameTimer()
    while GetGameTimer() - start < 10000 do
        PlayBinkMovie(movie)
        if GetBinkMovieState(movie) == 2 then DrawRectRt(movie, 0.5, 0.42, 0.62, 0.62, 0.0, 255, 255, 255, 255) end
        Wait(0)
    end
    StopBinkMovie(movie)
    ReleaseBinkMovie(movie)
end)
```

## TV adverts

| Name | What it shows | Seconds | Size | Sound | Subtitles |
|---|---|---|---|---|---|
| `TV/AD_ANGS` | Angstipan ad with a cartoon brain | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_BCK_BBQ` | Buck Me payment after a barbecue | 15.0 | 1920 × 1080 | yes | yes |
| `TV/AD_BCK_CPL` | Couple discussing Buck Me at a doorway | 15.6 | 1920 × 1080 | yes | yes |
| `TV/AD_BCK_PZZ` | Buck Me at a pizza delivery | 15.0 | 1920 × 1080 | yes | yes |
| `TV/AD_CHA` | Wild animals at the water's edge in a Chacey's ad | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_EAG` | Eager Beaver customer at the refrigerated aisle | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_ERIS` | Dark sports car in an Eris commercial | 56.0 | 1920 × 1080 | yes | yes |
| `TV/AD_ESP` | Spanish-language ad seen through a rearview mirror | 46.9 | 1920 × 1080 | yes | yes |
| `TV/AD_FLA` | Flaming-O's ad with a man in glasses | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_GELL` | Man in a red helmet beside a car | 31.2 | 1920 × 1080 | yes | yes |
| `TV/AD_JCLS` | Juice Loose carton and an animated orange | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_LEO` | Cartoon character holding a sign for the Leonida Lottery | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_LSTR` | Magnified strands in a hair colour ad | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_MNPD` | Man wearing a cap by a truck in an anti-aircraft ad | 90.5 | 1920 × 1080 | yes | yes |
| `TV/AD_MRBL` | Sauce dispensers above a Marbles conveyor belt | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_OJO` | Glowing particles above a table in the Ojo ad | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_PAT` | Glowing product shot for Patriot Beer | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_PEEW` | Peewee's restaurant fight shown on social media | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_PFST` | Rear lights of a car against black | 31.4 | 1920 × 1080 | yes | yes |
| `TV/AD_PHIL` | Phil's commercial in a gun shop | 45.1 | 1920 × 1080 | yes | yes |
| `TV/AD_PNDH` | Rocky shore in a Pindayho ad | 28.9 | 1920 × 1080 | yes | yes |
| `TV/AD_PWN_BOX` | Pißwasser Nein scene seen through a fence | 15.0 | 1920 × 1080 | yes | yes |
| `TV/AD_PWN_HTL` | Man sitting on a hotel bed in a Pißwasser ad | 15.0 | 1920 × 1080 | yes | yes |
| `TV/AD_PWN_TAT` | Tattooed man on a sofa in a Pißwasser ad | 15.0 | 1920 × 1080 | yes | yes |
| `TV/AD_RYDE` | Two people outside Fleeca in a RydeMe ad | 20.2 | 1920 × 1080 | yes | yes |
| `TV/AD_SCOO` | View through an open car door on a city street | 42.2 | 1920 × 1080 | yes | yes |
| `TV/AD_SCRT` | Club performer in a cosmetics ad | 30.0 | 1920 × 1080 | yes | yes |
| `TV/AD_SPR` | Green pickup at an interchange in a Sprunk ad | 45.0 | 1920 × 1080 | yes | yes |
| `TV/AD_ZMBX` | Figure seen beneath a vehicle in a ZMBX ad | 45.5 | 1920 × 1080 | yes | yes |
| `TV/INFO_BNB` | Presenter in a red jersey in front of a truck | 40.0 | 1920 × 1080 | yes | yes |
| `TV/INFO_EURO` | Man getting into a blue sports car | 71.1 | 1920 × 1080 | yes | yes |
| `TV/INFO_GRFN` | Shooting range promotion aimed at women | 45.0 | 1920 × 1080 | yes | yes |
| `TV/INFO_GRLD` | Geraldo Garcia legal advert with a woman at a desk | 94.7 | 1920 × 1080 | yes | yes |
| `TV/INFO_HNKS` | Man pointing at the viewer in a waffle restaurant | 76.1 | 1920 × 1080 | yes | yes |
| `TV/INFO_HRPR` | Outdoor gathering near a house and a funnel cloud | 30.0 | 1920 × 1080 | yes | yes |
| `TV/INFO_KNG` | Man in a cowboy hat at a tropical attraction | 68.0 | 1920 × 1080 | yes | yes |
| `TV/INFO_MRSH` | Alligator show sign at Marshland Animal Park | 30.0 | 1920 × 1080 | yes | yes |
| `TV/INFO_SNDS` | Older man assisted by two people in scrubs | 44.1 | 1920 × 1080 | yes | yes |
| `TV/INFO_STAT` | Red sports car in a Status Auto promotion | 32.7 | 1920 × 1080 | yes | yes |
| `TV/INFO_SWMP` | Airboat in a swamp pill commercial | 30.0 | 1920 × 1080 | yes | yes |
| `TV/INFO_THRL` | Three people beside an off-road vehicle | 51.9 | 1920 × 1080 | yes | yes |
| `TV/INFO_TISHA` | Banana costume in a Tisha Wocka store | 83.1 | 1920 × 1080 | yes | yes |
| `TV/PSA_CORN` | Tourist warning about a skin disease on a green card | 34.3 | 1920 × 1080 | yes | yes |
| `TV/PSA_DRUG` | Tourist warning about fake drug agents on a green card | 29.3 | 1920 × 1080 | yes | yes |
| `TV/PSA_DRVN` | Tourist warning about distracted drivers on a green card | 29.5 | 1920 × 1080 | yes | yes |
| `TV/PSA_EAGL` | Tourist warning about the Leonidan eagle on a green card | 27.5 | 1920 × 1080 | yes | yes |
| `TV/PSA_FURR_01` | Tourist warning about the ban on furries on a green card | 32.1 | 1920 × 1080 | yes | yes |
| `TV/PSA_FURR_02` | Tourist warning about furries and the ecosystem on a green card | 32.9 | 1920 × 1080 | yes | yes |
| `TV/PSA_GNSF` | Tourist warning about gun safety on a green card | 31.1 | 1920 × 1080 | yes | yes |
| `TV/PSA_HDDN` | Tourist warning about hidden recordings on a green card | 38.8 | 1920 × 1080 | yes | yes |
| `TV/PSA_HKRS` | Tourist warning about a fraudulent website on a green card | 29.8 | 1920 × 1080 | yes | yes |
| `TV/PSA_HURRI` | Tourist warning about hurricanes on a green card | 38.5 | 1920 × 1080 | yes | yes |
| `TV/PSA_LFJC` | Tourist warning about life jackets on a green card | 29.2 | 1920 × 1080 | yes | yes |
| `TV/PSA_MLSS` | Tourist warning about a search for Melissa on a green card | 27.0 | 1920 × 1080 | yes | yes |
| `TV/PSA_PNTY` | Tourist warning about underwear theft on a green card | 36.2 | 1920 × 1080 | yes | yes |

## TV programmes

| Name | What it shows | Seconds | Size | Sound | Subtitles |
|---|---|---|---|---|---|
| `TV/PROMO_AUDA` | Audacity trailer about a sinking world | 30.0 | 1920 × 1080 | yes | yes |
| `TV/PROMO_BOOTY` | Booty Bang promotion | 51.0 | 1920 × 1080 | yes | yes |
| `TV/PROMO_CELL` | Man in a car showroom in a promotional film | 138.2 | 1920 × 1080 | yes | yes |
| `TV/PROMO_INAB` | Prison trailer featuring an inmate in orange | 30.0 | 1920 × 1080 | yes | yes |
| `TV/PROMO_SENI` | Retirement promotion with a couple by a pool | 24.3 | 1920 × 1080 | yes | yes |
| `TV/PROMO_TIME` | Career retrospective with a man in white sunglasses | 78.3 | 1920 × 1080 | yes | yes |
| `TV/PROMO_YHTL` | Wide view of a hotel lounge | 145.0 | 1920 × 1080 | yes |  |
| `TV/SHOW_BYB_BLIND` | Cartoon with Jackie and Officer Whiskers outdoors | 277.8 | 1920 × 1080 | yes | yes |
| `TV/SHOW_BYB_CALF` | Jackie and the police cat face a calf | 238.1 | 1920 × 1080 | yes | yes |
| `TV/SHOW_BYB_COLLIE` | Close-up of the police cat in the collie episode | 279.0 | 1920 × 1080 | yes | yes |
| `TV/SHOW_BYB_GATE` | Jackie questions a sheep beside the police cat | 274.3 | 1920 × 1080 | yes | yes |
| `TV/SHOW_DCTR_KNYA_P1` | The Doctor, part 1, host in a white shirt | 282.2 | 1920 × 1080 | yes | yes |
| `TV/SHOW_DCTR_KNYA_P2` | The Doctor, part 2, guests on the studio set | 346.4 | 1920 × 1080 | yes | yes |
| `TV/SHOW_DEST_DRSS_P1` | Spanish serial, dress episode 1, three people arguing | 399.1 | 1920 × 1080 | yes | yes |
| `TV/SHOW_DEST_DRSS_P2` | Spanish serial, dress episode 2, couple on a balcony | 287.6 | 1920 × 1080 | yes | yes |
| `TV/SHOW_DEST_DRSS_P3` | Spanish serial, dress episode 3, couple face to face | 366.1 | 1920 × 1080 | yes | yes |
| `TV/SHOW_DEST_MEET_P1` | Spanish serial, meeting 1, woman in a church | 387.8 | 1920 × 1080 | yes | yes |
| `TV/SHOW_DEST_MEET_P2` | Spanish serial, meeting 2, cowboy on a bed | 533.8 | 1920 × 1080 | yes | yes |
| `TV/SHOW_DEST_MEET_P3` | Spanish serial, meeting 3, armed cowboy on a trail | 456.4 | 1920 × 1080 | yes | yes |
| `TV/SHOW_JNS_DATE` | The Johnsons cartoon, date episode in a car | 277.6 | 1920 × 1080 | yes | yes |
| `TV/SHOW_JNS_MAN` | The Johnsons cartoon, man at a computer | 283.2 | 1920 × 1080 | yes | yes |
| `TV/SHOW_JNS_NEIG` | The Johnsons cartoon, two women talking inside | 287.4 | 1920 × 1080 | yes | yes |
| `TV/SHOW_JNS_SCHO` | The Johnsons cartoon, youth outside a shop | 325.9 | 1920 × 1080 | yes | yes |
| `TV/SHOW_MACCA_EVID` | Macca cartoon with a pink reptile in sunglasses | 474.6 | 1920 × 1080 | yes | yes |
| `TV/SHOW_MACCA_RENT` | Macca cartoon with a purple character in a car | 446.2 | 1920 × 1080 | yes | yes |
| `TV/SHOW_RGHT_EDWO` | Animated superhero and a man making a phone call | 312.2 | 1920 × 1080 | yes | yes |
| `TV/SHOW_RGHT_FLAM` | Animated parade with a figure surrounded by flames | 306.4 | 1920 × 1080 | yes | yes |
| `TV/SHOW_RGHT_IMMI` | Animated superhero in the immigration episode | 308.8 | 1920 × 1080 | yes | yes |
| `TV/SHOW_RGHT_THEY` | Animated woman in a jacket in the pharmacy episode | 298.4 | 1920 × 1080 | yes | yes |
| `TV/SHOW_TRN_HTL_P1` | Hotel episode 1, conversation outside the building | 250.7 | 1920 × 1080 | yes | yes |
| `TV/SHOW_TRN_HTL_P2` | Hotel episode 2, couple at a restaurant table | 218.3 | 1920 × 1080 | yes | yes |
| `TV/SHOW_TRN_TOUR_P1` | Tour part 1, conversation on a palm-lined promenade | 202.0 | 1920 × 1080 | yes | yes |
| `TV/SHOW_TRN_TOUR_P2` | Tour part 2, two people overlooking the city | 305.0 | 1920 × 1080 | yes | yes |
| `TV/SHOW_WDIH_COLD_P1` | Cold episode 1, man in pink inside a house | 187.5 | 1920 × 1080 | yes | yes |
| `TV/SHOW_WDIH_COLD_P2` | Cold episode 2, woman in blue medical scrubs | 368.1 | 1920 × 1080 | yes | yes |
| `TV/SHOW_WDW_ANNA` | Studio game show with Anna on a bright pink set | 323.7 | 1920 × 1080 | yes | yes |

## TV news

| Name | What it shows | Seconds | Size | Sound | Subtitles |
|---|---|---|---|---|---|
| `TV/NEWS_AMB_WZL_BBL` | Weazel News report about cosmetic surgery | 122.8 | 1920 × 1080 | yes | yes |
| `TV/NEWS_AMB_WZL_MNGRV` | Weazel News shows a grainy Mister Mangrove video | 149.4 | 1920 × 1080 | yes | yes |
| `TV/NEWS_AMB_WZL_PRSN` | Weazel News on the release of a prisoner | 147.1 | 1920 × 1080 | yes | yes |
| `TV/NEWS_AMB_WZL_SRTDD` | Weazel reporter by a tugboat on Sir Todd Bancroft | 145.4 | 1920 × 1080 | yes | yes |
| `TV/NEWS_AMB_WZL_STCK` | Weazel reporter covering a playground drug war | 136.9 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_MEGA_CLB_MEET` | Reporter outside the new Megamundo offices | 194.5 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_MEGA_MNY_PARTY_EXT_P7_T04_MEDIA` | Megamundo covers Andrés de León high above Vice City | 157.3 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_MEGA_MNY_PARTY_FAP` | Megamundo reports on the attack at its new headquarters | 172.7 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_AIR_TRUCK` | Weazel reports on a highway robbery | 181.2 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_BANANA` | Weazel on Bilgeco sanctions and the banana trade | 167.1 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_BIL_CONFR` | Weazel updates the hunt for a couple in Leonida | 159.5 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_BIL_FUN` | Weazel on the illegal drug trade | 203.2 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_BIL_WHEEL` | Weazel on the shootout at Vice City Hospital | 177.8 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_CI_UP_HLBDB` | Weazel on a driver shot in traffic | 169.5 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_COA_RAID` | Weazel announces the end of the manhunt | 100.2 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_CSC_ECO_MONK` | Weazel on a Dodos Rising protest | 184.6 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_CSC_STU_STADM` | Weazel covers chaos at the Courtland Park tennis complex | 106.4 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_GRSS` | Weazel follows up on the Grassrivers shooting | 146.3 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_INT_CHASE` | Weazel on cocaine aboard a cargo ship | 185.7 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_MNY_PARTY_EXT_P7_T04_MEDIA` | Weazel shows a man hanging from a helicopter | 161.3 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_MTL_WAKE_INT` | Weazel reports from the Grassrivers crime scene | 173.6 | 1920 × 1080 | yes | yes |
| `TV/NEWS_NAR_WZL_ROB_BANK` | Weazel reports on crime figures and bank raids | 168.7 | 1920 × 1080 | yes | yes |

## TV channels and music

| Name | What it shows | Seconds | Size | Sound | Subtitles |
|---|---|---|---|---|---|
| `TV/BRND_MEGA_BREAK` | Megamundo commercial break in bright colours | 5.0 | 1920 × 1080 | yes |  |
| `TV/BRND_MEGA_IDNT_LONG` | Long Megamundo ident with a reality TV title | 15.0 | 1920 × 1080 | yes |  |
| `TV/BRND_MEGA_IDNT_SHRT` | Short Megamundo ident with coloured circles | 5.0 | 1920 × 1080 | yes |  |
| `TV/BRND_VL_ADHE` | VL advertising slot invitation on turquoise | 10.0 | 1920 × 1080 | yes |  |
| `TV/BRND_VL_IDNT_BEAC` | VL beach spot with a boat near shore | 10.0 | 1920 × 1080 | yes |  |
| `TV/BRND_VL_IDNT_CLTR` | VL arts spot with an outdoor sculpture | 10.0 | 1920 × 1080 | yes |  |
| `TV/BRND_VL_IDNT_NGHT` | VL nightlife spot in a rooftop lounge | 10.0 | 1920 × 1080 | yes |  |
| `TV/BRND_VL_IDNT_SHOP` | VL shopping spot outside Le Chien | 10.0 | 1920 × 1080 | yes |  |
| `TV/BRND_VL_IDNT_WETL` | VL wildlife spot with a boat in the wetlands | 10.0 | 1920 × 1080 | yes |  |
| `TV/BRND_WZL_BREAK` | Red, white and blue Weazel commercial break | 5.0 | 1920 × 1080 | yes |  |
| `TV/BRND_WZL_IDNT_LONG` | Long Weazel ident with geometric blocks | 15.0 | 1920 × 1080 | yes |  |
| `TV/BRND_WZL_IDNT_SHRT` | Short Weazel ident in red and blue | 5.0 | 1920 × 1080 | yes |  |
| `TV/BRND_WZL_PROMO_BYB` | Weazel trailer with Jackie reading a book | 30.0 | 1920 × 1080 | yes | yes |
| `TV/BRND_WZL_PROMO_DCTR` | Weazel trailer for The Doctor with its host | 30.0 | 1920 × 1080 | yes | yes |
| `TV/BRND_WZL_PROMO_JNS` | Weazel trailer for the Johnsons cartoon | 30.0 | 1920 × 1080 | yes | yes |
| `TV/BRND_WZL_PROMO_RGHT` | Weazel trailer with a masked cartoon hero | 30.0 | 1920 × 1080 | yes | yes |
| `TV/BRND_WZL_PROMO_TRN` | Weazel trailer with a pink car on a city street | 31.0 | 1920 × 1080 | yes | yes |
| `TV/BRND_WZL_PROMO_WDW` | Weazel game show trailer with a seated audience | 15.0 | 1920 × 1080 | yes | yes |
| `TV/MUS_DMZ` | Music video with a performer under pink lighting | 109.0 | 1280 × 720 | yes |  |
| `TV/MUS_HIP_SCFL` | Hip-hop performer in front of a car | 60.0 | 1280 × 720 | yes |  |
| `TV/MUS_HIP_TWRB` | Hip-hop video with a bright golden flare | 59.4 | 1280 × 720 | yes |  |

## Basketball

| Name | What it shows | Seconds | Size | Sound | Subtitles |
|---|---|---|---|---|---|
| `TV/SPRT/BSKT/B_COA_LS_01` | Basketball, coach on the sideline (B LS 01) | 2.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_COA_WIN_01` | Basketball, coach on the sideline (B WIN 01) | 2.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_COA_WIN_02` | Basketball, coach on the sideline (B WIN 02) | 2.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_COA_WIN_03` | Basketball, coach on the sideline (B WIN 03) | 3.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_COA_WIN_04` | Basketball, coach on the sideline (B WIN 04) | 2.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_COA_WIN_05` | Basketball, coach on the sideline (B WIN 05) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_COA_WIN_06` | Basketball, coach on the sideline (B WIN 06) | 3.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_COA_WIN_07` | Basketball, coach on the sideline (B WIN 07) | 3.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_LS_01` | Basketball, spectators in the stands (B LS 01) | 2.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_LS_02` | Basketball, spectators in the stands (B LS 02) | 2.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_LS_03` | Basketball, spectators in the stands (B LS 03) | 3.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_LS_04` | Basketball, spectators in the stands (B LS 04) | 2.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_01` | Basketball, spectators in the stands (B NT 01) | 3.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_02` | Basketball, spectators in the stands (B NT 02) | 3.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_03` | Basketball, spectators in the stands (B NT 03) | 2.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_04` | Basketball, spectators in the stands (B NT 04) | 3.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_05` | Basketball, spectators in the stands (B NT 05) | 4.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_06` | Basketball, spectators in the stands (B NT 06) | 2.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_07` | Basketball, spectators in the stands (B NT 07) | 2.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_08` | Basketball, spectators in the stands (B NT 08) | 2.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_09` | Basketball, spectators in the stands (B NT 09) | 2.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_10` | Basketball, spectators in the stands (B NT 10) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_11` | Basketball, spectators in the stands (B NT 11) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_12` | Basketball, spectators in the stands (B NT 12) | 1.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_13` | Basketball, spectators in the stands (B NT 13) | 2.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_14` | Basketball, spectators in the stands (B NT 14) | 1.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_15` | Basketball, spectators in the stands (B NT 15) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_16` | Basketball, spectators in the stands (B NT 16) | 2.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_17` | Basketball, spectators in the stands (B NT 17) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_18` | Basketball, spectators in the stands (B NT 18) | 2.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_19` | Basketball, spectators in the stands (B NT 19) | 2.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_20` | Basketball, spectators in the stands (B NT 20) | 2.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_21` | Basketball, spectators in the stands (B NT 21) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_22` | Basketball, spectators in the stands (B NT 22) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_23` | Basketball, spectators in the stands (B NT 23) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_24` | Basketball, spectators in the stands (B NT 24) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_25` | Basketball, spectators in the stands (B NT 25) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_26` | Basketball, spectators in the stands (B NT 26) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_27` | Basketball, spectators in the stands (B NT 27) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_28` | Basketball, spectators in the stands (B NT 28) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_29` | Basketball, spectators in the stands (B NT 29) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_30` | Basketball, spectators in the stands (B NT 30) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_31` | Basketball, spectators in the stands (B NT 31) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_32` | Basketball, spectators in the stands (B NT 32) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_33` | Basketball, spectators in the stands (B NT 33) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_34` | Basketball, spectators in the stands (B NT 34) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_35` | Basketball, spectators in the stands (B NT 35) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_36` | Basketball, spectators in the stands (B NT 36) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_37` | Basketball, spectators in the stands (B NT 37) | 2.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_38` | Basketball, spectators in the stands (B NT 38) | 6.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_39` | Basketball, spectators in the stands (B NT 39) | 3.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_NT_40` | Basketball, spectators in the stands (B NT 40) | 4.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_RAN_01` | Basketball, spectators in the stands (B RAN 01) | 2.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_RAN_02` | Basketball, spectators in the stands (B RAN 02) | 4.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_RAN_03` | Basketball, spectators in the stands (B RAN 03) | 5.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_WIN_01` | Basketball, spectators in the stands (B WIN 01) | 3.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_WIN_02` | Basketball, spectators in the stands (B WIN 02) | 3.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_CR_WIN_05` | Basketball, spectators in the stands (B WIN 05) | 3.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_LS_01` | Basketball, game action (B LS 01) | 6.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_LS_02` | Basketball, game action (B LS 02) | 6.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_LS_03` | Basketball, game action (B LS 03) | 11.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_LS_04` | Basketball, game action (B LS 04) | 8.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_01` | Basketball, game action (B WIN 01) | 5.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_02` | Basketball, game action (B WIN 02) | 5.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_03` | Basketball, game action (B WIN 03) | 6.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_04` | Basketball, game action (B WIN 04) | 6.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_05` | Basketball, game action (B WIN 05) | 4.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_06` | Basketball, game action (B WIN 06) | 7.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_06_RP` | Basketball, game action (B WIN 06 RP) | 5.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_07` | Basketball, game action (B WIN 07) | 8.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_08` | Basketball, game action (B WIN 08) | 6.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_09` | Basketball, game action (B WIN 09) | 6.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_10` | Basketball, game action (B WIN 10) | 7.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_11` | Basketball, game action (B WIN 11) | 6.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_12` | Basketball, game action (B WIN 12) | 5.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_12_RP` | Basketball, game action (B WIN 12 RP) | 7.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_13` | Basketball, game action (B WIN 13) | 8.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_15` | Basketball, game action (B WIN 15) | 5.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_18` | Basketball, game action (B WIN 18) | 6.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_19` | Basketball, game action (B WIN 19) | 6.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_20` | Basketball, game action (B WIN 20) | 8.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_21` | Basketball, game action (B WIN 21) | 7.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_23` | Basketball, game action (B WIN 23) | 8.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_25` | Basketball, game action (B WIN 25) | 7.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_26` | Basketball, game action (B WIN 26) | 10.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_27` | Basketball, game action (B WIN 27) | 5.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_28` | Basketball, game action (B WIN 28) | 5.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_29` | Basketball, game action (B WIN 29) | 5.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_29_RP` | Basketball, game action (B WIN 29 RP) | 6.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_30` | Basketball, game action (B WIN 30) | 8.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_31` | Basketball, game action (B WIN 31) | 6.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_32` | Basketball, game action (B WIN 32) | 6.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_33` | Basketball, game action (B WIN 33) | 5.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_34` | Basketball, game action (B WIN 34) | 5.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_34_RP` | Basketball, game action (B WIN 34 RP) | 6.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_35` | Basketball, game action (B WIN 35) | 5.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_36` | Basketball, game action (B WIN 36) | 6.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_37` | Basketball, game action (B WIN 37) | 5.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_38` | Basketball, game action (B WIN 38) | 5.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_GM_WIN_39` | Basketball, game action (B WIN 39) | 7.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_LS_01` | Basketball, players on court (B LS 01) | 2.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_LS_02` | Basketball, players on court (B LS 02) | 2.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_LS_03` | Basketball, players on court (B LS 03) | 4.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_LS_04` | Basketball, players on court (B LS 04) | 1.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_LS_05` | Basketball, players on court (B LS 05) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_LS_06` | Basketball, players on court (B LS 06) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_LS_07` | Basketball, players on court (B LS 07) | 3.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_LS_08` | Basketball, players on court (B LS 08) | 4.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_LS_09` | Basketball, players on court (B LS 09) | 5.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_LS_10` | Basketball, players on court (B LS 10) | 5.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_NT_01` | Basketball, players on court (B NT 01) | 3.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_NT_02` | Basketball, players on court (B NT 02) | 2.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_NT_03` | Basketball, players on court (B NT 03) | 2.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_NT_04` | Basketball, players on court (B NT 04) | 3.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_NT_05` | Basketball, players on court (B NT 05) | 2.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_NT_06` | Basketball, players on court (B NT 06) | 3.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_NT_07` | Basketball, players on court (B NT 07) | 6.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_NT_08` | Basketball, players on court (B NT 08) | 7.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_RAN_01` | Basketball, players on court (B RAN 01) | 3.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_RAN_02` | Basketball, players on court (B RAN 02) | 4.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_RAN_03` | Basketball, players on court (B RAN 03) | 7.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_RAN_04` | Basketball, players on court (B RAN 04) | 2.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_RAN_05` | Basketball, players on court (B RAN 05) | 4.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_RAN_06` | Basketball, players on court (B RAN 06) | 5.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_RAN_07` | Basketball, players on court (B RAN 07) | 4.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_RAN_08` | Basketball, players on court (B RAN 08) | 4.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_WIN_01` | Basketball, players on court (B WIN 01) | 2.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_WIN_02` | Basketball, players on court (B WIN 02) | 5.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_WIN_03` | Basketball, players on court (B WIN 03) | 3.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_WIN_04` | Basketball, players on court (B WIN 04) | 3.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_WIN_05` | Basketball, players on court (B WIN 05) | 2.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_WIN_06` | Basketball, players on court (B WIN 06) | 2.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_WIN_07` | Basketball, players on court (B WIN 07) | 2.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/B_PL_WIN_08` | Basketball, players on court (B WIN 08) | 2.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/BRND_SPRT_IDNT_LONG` | Sports channel ident with a gold pattern, long | 10.0 | 1280 × 720 | yes |  |
| `TV/SPRT/BSKT/BRND_SPRT_IDNT_SHRT` | Sports channel ident with a gold pattern, short | 5.0 | 1280 × 720 | yes |  |
| `TV/SPRT/BSKT/R_COA_LS_01` | Basketball, coach on the sideline (R LS 01) | 3.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_01` | Basketball, coach on the sideline (R WIN 01) | 5.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_02` | Basketball, coach on the sideline (R WIN 02) | 2.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_03` | Basketball, coach on the sideline (R WIN 03) | 2.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_04` | Basketball, coach on the sideline (R WIN 04) | 4.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_05` | Basketball, coach on the sideline (R WIN 05) | 2.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_06` | Basketball, coach on the sideline (R WIN 06) | 5.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_07` | Basketball, coach on the sideline (R WIN 07) | 2.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_08` | Basketball, coach on the sideline (R WIN 08) | 2.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_09` | Basketball, coach on the sideline (R WIN 09) | 1.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_10` | Basketball, coach on the sideline (R WIN 10) | 4.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_COA_WIN_11` | Basketball, coach on the sideline (R WIN 11) | 4.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_CR_LS_01` | Basketball, spectators in the stands (R LS 01) | 5.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_CR_LS_02` | Basketball, spectators in the stands (R LS 02) | 4.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_CR_LS_03` | Basketball, spectators in the stands (R LS 03) | 2.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_CR_RAN_01` | Basketball, spectators in the stands (R RAN 01) | 5.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_CR_WIN_02` | Basketball, spectators in the stands (R WIN 02) | 4.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_CR_WIN_04` | Basketball, spectators in the stands (R WIN 04) | 3.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_LS_01` | Basketball, game action (R LS 01) | 6.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_LS_02` | Basketball, game action (R LS 02) | 8.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_LS_03` | Basketball, game action (R LS 03) | 9.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_LS_04` | Basketball, game action (R LS 04) | 7.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_LS_05` | Basketball, game action (R LS 05) | 5.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_01` | Basketball, game action (R WIN 01) | 6.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_02` | Basketball, game action (R WIN 02) | 5.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_02_RP` | Basketball, game action (R WIN 02 RP) | 7.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_03` | Basketball, game action (R WIN 03) | 5.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_04` | Basketball, game action (R WIN 04) | 6.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_05` | Basketball, game action (R WIN 05) | 8.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_06` | Basketball, game action (R WIN 06) | 7.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_08` | Basketball, game action (R WIN 08) | 8.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_09` | Basketball, game action (R WIN 09) | 5.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_09_RP` | Basketball, game action (R WIN 09 RP) | 5.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_10` | Basketball, game action (R WIN 10) | 8.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_10_RP` | Basketball, game action (R WIN 10 RP) | 7.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_11` | Basketball, game action (R WIN 11) | 5.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_12` | Basketball, game action (R WIN 12) | 8.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_13` | Basketball, game action (R WIN 13) | 6.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_14` | Basketball, game action (R WIN 14) | 6.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_14_RP` | Basketball, game action (R WIN 14 RP) | 6.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_15` | Basketball, game action (R WIN 15) | 7.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_16` | Basketball, game action (R WIN 16) | 9.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_17` | Basketball, game action (R WIN 17) | 8.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_17_RP` | Basketball, game action (R WIN 17 RP) | 4.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_18` | Basketball, game action (R WIN 18) | 4.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_19` | Basketball, game action (R WIN 19) | 8.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_20` | Basketball, game action (R WIN 20) | 8.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_21` | Basketball, game action (R WIN 21) | 8.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_23` | Basketball, game action (R WIN 23) | 6.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_24` | Basketball, game action (R WIN 24) | 8.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_24_RP` | Basketball, game action (R WIN 24 RP) | 6.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_26` | Basketball, game action (R WIN 26) | 8.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_27` | Basketball, game action (R WIN 27) | 6.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_27_RP` | Basketball, game action (R WIN 27 RP) | 4.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_28` | Basketball, game action (R WIN 28) | 5.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_29` | Basketball, game action (R WIN 29) | 5.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_32` | Basketball, game action (R WIN 32) | 3.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_33` | Basketball, game action (R WIN 33) | 5.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_34` | Basketball, game action (R WIN 34) | 6.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_35` | Basketball, game action (R WIN 35) | 7.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_36` | Basketball, game action (R WIN 36) | 3.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_37` | Basketball, game action (R WIN 37) | 4.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_GM_WIN_38` | Basketball, game action (R WIN 38) | 7.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_LS_01` | Basketball, players on court (R LS 01) | 6.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_LS_04` | Basketball, players on court (R LS 04) | 3.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_LS_05` | Basketball, players on court (R LS 05) | 5.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_LS_06` | Basketball, players on court (R LS 06) | 2.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_LS_07` | Basketball, players on court (R LS 07) | 3.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_LS_11` | Basketball, players on court (R LS 11) | 4.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_LS_12` | Basketball, players on court (R LS 12) | 4.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_LS_13` | Basketball, players on court (R LS 13) | 3.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_NT_02` | Basketball, players on court (R NT 02) | 4.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_NT_04` | Basketball, players on court (R NT 04) | 2.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_NT_05` | Basketball, players on court (R NT 05) | 3.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_NT_06` | Basketball, players on court (R NT 06) | 3.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_NT_10` | Basketball, players on court (R NT 10) | 4.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_NT_11` | Basketball, players on court (R NT 11) | 3.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_NT_12` | Basketball, players on court (R NT 12) | 7.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_RAN_01` | Basketball, players on court (R RAN 01) | 6.6 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_RAN_02` | Basketball, players on court (R RAN 02) | 6.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_RAN_03` | Basketball, players on court (R RAN 03) | 5.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_RAN_05` | Basketball, players on court (R RAN 05) | 6.9 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_RAN_06` | Basketball, players on court (R RAN 06) | 4.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_RAN_07` | Basketball, players on court (R RAN 07) | 4.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_RAN_09` | Basketball, players on court (R RAN 09) | 4.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_RAN_10` | Basketball, players on court (R RAN 10) | 1.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_RAN_12` | Basketball, players on court (R RAN 12) | 6.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_WIN_01` | Basketball, players on court (R WIN 01) | 3.0 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_WIN_02` | Basketball, players on court (R WIN 02) | 2.3 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_WIN_03` | Basketball, players on court (R WIN 03) | 4.7 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_WIN_04` | Basketball, players on court (R WIN 04) | 4.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_WIN_05` | Basketball, players on court (R WIN 05) | 2.8 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_WIN_06` | Basketball, players on court (R WIN 06) | 2.4 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_WIN_07` | Basketball, players on court (R WIN 07) | 3.2 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_WIN_09` | Basketball, players on court (R WIN 09) | 7.1 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_WIN_10` | Basketball, players on court (R WIN 10) | 3.5 | 1280 × 720 |  |  |
| `TV/SPRT/BSKT/R_PL_WIN_12` | Basketball, players on court (R WIN 12) | 3.8 | 1280 × 720 |  |  |

## On the phone

| Name | What it shows | Seconds | Size | Sound | Subtitles |
|---|---|---|---|---|---|
| `snapmatic/SM_V_ANDR_SG4127_VIDEO` | Person in a hat by a lamp | 10.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_ANDR_SG4128_VIDEO` | Person hanging from a helicopter | 5.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_ANDY_SG5628_VIDEO` | Woman smoking on a sofa | 27.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BILY_SG3438_VIDEO` | Man opening a can by the water | 10.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BSSJ_SG3890_VIDEO` | Beefslap and Sweatjuicy, shot off the head | 13.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BSSJ_SG3892_VIDEO` | Beefslap and Sweatjuicy, quad bike stunt | 14.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BSSJ_SG3893_VIDEO` | Beefslap and Sweatjuicy, smoking truck | 12.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BSSJ_SG3894_VIDEO` | Beefslap and Sweatjuicy, taste test | 37.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BSSJ_SG3896_VIDEO` | Beefslap and Sweatjuicy, head on fire | 23.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BSSJ_SG3898_VIDEO` | Beefslap and Sweatjuicy, champion of the shot | 14.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BSSJ_SG3899_VIDEO` | Beefslap and Sweatjuicy, sledgehammer | 21.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BSSJ_SG3900_VIDEO` | Beefslap and Sweatjuicy, fireworks | 22.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BSSJ_SG3901_VIDEO` | Beefslap and Sweatjuicy, jump from a ladder | 17.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BSSJ_SG3902_VIDEO` | Beefslap and Sweatjuicy, tug of war | 30.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BTYB_SG4123_VIDEO` | Booty Bang advert, 1 | 8.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BTYB_SG4124_VIDEO` | Booty Bang advert, 2 | 7.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BTYB_SG4125_VIDEO` | Booty Bang advert, 3 | 10.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_BTYB_SG4126_VIDEO` | Booty Bang advert, 4 | 9.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_CCHI_SG4130_VIDEO` | Man in front of a camper van | 10.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_CCHI_SG4132_VIDEO` | Man driving a camper van | 21.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_CLBS_SG19298_VIDEO` | Selfie in a nightclub | 6.1 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_CLUB_SG3654_VIDEO` | Party on a boat | 15.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_CLUB_SG3660_VIDEO` | Man jumping off a boat | 8.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_DIMZ_SG19954_VIDEO` | Real Dimez on stage | 15.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_DIMZ_SG2579_VIDEO` | Real Dimez, tattoo | 7.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_DIMZ_SG2582_VIDEO` | Real Dimez in front of flames | 5.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_DIMZ_SG7686_VIDEO` | Real Dimez on a night out | 6.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_DODO_SG15_VIDEO` | Bearded man in a red bandana | 36.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_DONI_SG919_VIDEO` | Man in yellow glasses under fake snow | 3.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_FARM_SG5579_VIDEO` | Giant strawberry | 5.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_FRED_SG3627_VIDEO` | Man at Ripe Pickns Grove | 11.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_FRED_SG3628_VIDEO` | Keep out sign on a fence | 12.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GAUR_SG4617_VIDEO` | Car park seen by a security camera | 15.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GAUR_SG4618_VIDEO` | City street at night | 16.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG1079_VIDEO` | Person leaning over a dark pickup | 16.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG1770_VIDEO` | Nightclub clip with a message at the top | 15.1 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2025_VIDEO` | Broken hearts over a wooded river | 8.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG224_VIDEO` | Alligator among reeds | 12.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG225_VIDEO` | Rescue workers near a yellow slide | 19.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2376_VIDEO` | Night street filmed from a car | 22.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2404_VIDEO` | Crowd at King Gator | 18.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2407_VIDEO` | Sunglasses on the ground | 12.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2472_VIDEO` | Passenger in a pink car at night | 14.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2507_VIDEO` | Scuffle outside a fast food restaurant | 9.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2508_VIDEO` | Person falling over a railing | 8.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2545_VIDEO` | Night footage of an officer and a man | 18.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2546_VIDEO` | Man in an open-sided shelter | 12.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2614_VIDEO` | Woman and aircraft engine beside the water | 13.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2662_VIDEO` | Person in the road near a passing truck | 7.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2943_VIDEO` | Woman lifting a barbell | 12.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2947_VIDEO` | American flag in smoke | 8.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2961_VIDEO` | Man in glasses at a studio microphone | 40.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2963_VIDEO` | Side view of the studio guest | 42.1 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2994_VIDEO` | Person on the roof of a city train | 8.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2995_VIDEO` | Bearded man wearing headphones outdoors | 8.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG2996_VIDEO` | Man on the ground outside a garage | 11.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3071_VIDEO` | Fishing rod seen from a boat | 7.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3074_VIDEO` | Woman seated outside at night | 16.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3076_VIDEO` | Equestrian statue with an attempt counter | 16.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3172_VIDEO` | Woman with turquoise hair at the airport | 24.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3173_VIDEO` | Two ground crew members on the apron | 9.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3230_VIDEO` | Dark trees under a warning caption | 12.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3305_VIDEO` | Man carrying a tool in the woods | 8.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3320_VIDEO` | Porch camera view of a man leaving | 10.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG332_VIDEO` | Man leaning into a car | 23.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG333_VIDEO` | Woman filming herself in a car | 14.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3357_VIDEO` | Two men dancing indoors | 10.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG349_VIDEO` | Man pushing a scooter through water | 8.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG350_VIDEO` | Woman crossing floodwater | 12.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3533_VIDEO` | Man lifting dumbbells on a dock | 10.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG354_VIDEO` | Woman in white sunglasses by a yellow car | 17.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3583_VIDEO` | Silhouette in grainy night footage | 16.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG3824_VIDEO` | Man sitting on the pavement with a helmet nearby | 16.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG427_VIDEO` | Man in a red shirt outside a house | 7.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG458_VIDEO` | Gator Parking sign | 12.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG459_VIDEO` | Lower back tattoo and peach sticker | 18.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG4847_VIDEO` | Pawn shop entrance | 33.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG539_VIDEO` | Beachgoer with a bird flying by | 16.1 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG5469_VIDEO` | Juice Loose orange juice carton | 7.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG5470_VIDEO` | Two pieces of fruit over a round base | 11.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG5471_VIDEO` | Chicken sandwich in a boxing ring | 5.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG551_VIDEO` | Group sitting on the sidewalk | 13.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG553_VIDEO` | Man on a nightclub stage | 12.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG555_VIDEO` | Woman facing an alligator in a yard | 13.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG558_VIDEO` | Man at a desk by a large window | 17.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG561_VIDEO` | People in a convenience store | 21.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG58_VIDEO` | Person leaning out of a white car at night | 8.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG684_VIDEO` | Police escort at night | 21.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG685_VIDEO` | Man beside a car in front of graffiti | 17.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG686_VIDEO` | Dashcam view of a pickup and pedestrians | 16.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG689_VIDEO` | Two people grappling outside double doors | 10.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG691_VIDEO` | Forklift in the street | 18.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG693_VIDEO` | Police officers near palm trees | 4.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG716_VIDEO` | View down a crane above the city | 8.1 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG731_VIDEO` | Man facing a shop shelf | 17.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG733_VIDEO` | Street outside a shop entrance | 16.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG735_VIDEO` | Shopping cart filmed by a security camera | 10.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG737_VIDEO` | Dark animal in long grass | 11.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG828_VIDEO` | Wonder Whale roadside attraction | 13.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG831_VIDEO` | Garbage bags near a beach | 9.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GECO_SG916_VIDEO` | Colourful mural in the Decor District | 13.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GENT_SG4853_VIDEO` | Backyard wrestling | 11.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_GRAY_SG3694_VIDEO` | Man in the woods | 22.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_HUNT_SG4849_VIDEO` | Bret Vogel introduces himself | 39.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_HUNT_SG4850_VIDEO` | Man in camouflage trousers kneeling on a porch | 29.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_JKSN_SG3903_VIDEO` | Jackson Strap gives his advice | 33.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_JKSN_SG3904_VIDEO` | Jackson Strap in his car | 38.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_JKSN_SG3905_VIDEO` | Jackson Strap on the road to success | 23.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_KNTN_SG5167_VIDEO` | Island Dreams advert | 23.1 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_KOLT_SG4411_VIDEO` | Two men and a motorcycle | 21.2 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_KOTR_SG2603_VIDEO` | King of Trunk, angry woman | 11.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_KOTR_SG2610_VIDEO` | King of Trunk, hiding in the trunk | 12.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_KOTR_SG2613_VIDEO` | King of Trunk, the police | 25.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_KTTY_SG3908_VIDEO` | Kitty's commute | 10.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_MTIA_SG887_VIDEO` | Mattia in a bar | 4.1 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_MTIA_SG893_VIDEO` | Mattia on a night out | 6.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_MTIA_SG900_VIDEO` | Mattia, « Vice City baby » | 10.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_ORCA_SG4129_VIDEO` | Man at a shooting range | 20.1 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PAPA_SG19413_VIDEO` | Motorcycle jump at the tennis park, AudaCity | 10.9 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PAPA_SG3587_VIDEO` | AudaCity party | 8.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PAPA_SG3589_VIDEO` | Motorcycle crash, AudaCity | 7.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PAPA_SG3590_VIDEO` | Motorcycle jump at the tennis park | 21.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PAPA_SG3592_VIDEO` | Man eating on his own | 8.4 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PAPA_SG3594_VIDEO` | Walk on the beach | 13.6 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PAPA_SG3823_VIDEO` | Black Dragon Billy | 24.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PAPA_SG7901_VIDEO` | AudaCity advert, masked man | 30.0 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PCWG_SG3907_VIDEO` | Bearded man giving advice | 16.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PRES_SG8138_VIDEO` | Man in a pool, seen from afar | 30.9 | 864 × 1536 | yes |  |
| `snapmatic/SM_V_PTTY_SG3822_VIDEO` | Street seen from a moving car | 23.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_PTTY_SG5700_VIDEO` | Dirt bike wheel | 6.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_SHIT_SG3349_VIDEO` | Gunshot in the dark | 39.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_SHIT_SG4410_VIDEO` | Benny Boo introduces himself | 24.7 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_SHIT_SG4414_VIDEO` | Benny Boo in the street | 16.1 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_SHRL_SG909_VIDEO` | Plastic flamingo in a garden | 14.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_SNSN_SG4412_VIDEO` | San4San by a blue car | 13.5 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_SNSN_SG4413_VIDEO` | San4San, money on the ground | 14.8 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_STRY_SG3825_VIDEO` | Person hanging from a helicopter in front of the sun | 5.3 | 720 × 1280 | yes |  |
| `snapmatic/SM_V_VCCC_SG5543_VIDEO` | Night drive in an old car | 12.9 | 720 × 1280 | yes |  |
| `text_messages/TXT_AIR_TRAIN_EXT2_LUCIA` | Lucia's message about the gym | 2.0 | 1000 × 750 |  |  |
| `text_messages/TXT_BIL_CONFR_MCS1_RECOVER_DRIVE` | Text about recovering a drive | 9.0 | 1000 × 600 |  |  |
| `text_messages/TXT_BIL_FUN_MCS17_SUBSTANCE_PICKUP` | Text about picking up a substance | 9.0 | 1000 × 800 |  |  |
| `text_messages/TXT_BIL_MOTEL_INT_JASON` | Jason's motel message | 9.0 | 1000 × 500 |  |  |
| `text_messages/TXT_BIL_PENT_MCS32_DINER_FUNDS_JASON_ALIVE_01` | Text about funds at the diner, Jason alive | 5.0 | 1000 × 600 |  |  |
| `text_messages/TXT_BIL_PENT_MCS32_DINER_FUNDS_JASON_DEAD_01` | Text about funds at the diner, Jason dead | 5.0 | 1000 × 600 |  |  |
| `text_messages/TXT_BIL_PENT_MCS36_MOTEL_JASON_ALIVE_01` | Motel message, Jason alive | 5.0 | 1000 × 750 |  |  |
| `text_messages/TXT_BIL_PENT_MCS43_HOME_FUNDS_JASON_ALIVE_01` | Text about funds at home 1 | 5.0 | 1000 × 600 |  |  |
| `text_messages/TXT_BIL_PENT_MCS43_HOME_FUNDS_JASON_ALIVE_02` | Text about funds at home 2 | 5.0 | 1000 × 500 |  |  |
| `text_messages/TXT_BIL_PICK_INT` | Message during a pickup | 3.5 | 1000 × 400 |  |  |
| `text_messages/TXT_CSC_ECO_FINAL_MCS1_EGG_HATCH_JASON` | Hatching message, Jason version | 9.0 | 1000 × 750 |  |  |
| `text_messages/TXT_CSC_ECO_FINAL_MCS1_EGG_HATCH_LUCIA` | Hatching message, Lucia version | 9.0 | 1000 × 750 |  |  |
| `text_messages/TXT_INT_AIR_EXT_RS1` | Message on the phone | 5.0 | 1000 × 550 |  |  |
| `text_messages/TXT_INT_PRISO_MCS3_OUTSIDE_DRINKS_01` | Text about drinks outside prison 1 | 5.0 | 1000 × 500 |  |  |
| `text_messages/TXT_INT_PRISO_MCS3_OUTSIDE_DRINKS_02` | Text about drinks outside prison 2 | 9.0 | 1000 × 600 |  |  |
| `text_messages/TXT_MNY_PARTY_MCS2_ELEVATOR_IDEA_02` | Elevator idea at the party, message 2 | 9.0 | 1000 × 500 |  |  |
| `text_messages/TXT_MNY_PARTY_MCS2_ELEVATOR_IDEA_03` | Elevator idea at the party, message 3 | 9.0 | 1000 × 600 |  |  |
| `text_messages/TXT_ROB_BANK_EXT_RAUL` | Raúl's bank robbery message | 5.0 | 1000 × 600 |  |  |
| `text_messages/TXT_SWS_BBLUC_IG6_ENTER_GYM` | Message about entering the gym | 9.0 | 1000 × 700 |  |  |

## Arcade games

| Name | What it shows | Seconds | Size | Sound | Subtitles |
|---|---|---|---|---|---|
| `ArcadeGames/BFYB_IDLE_SCREEN_BINK` | Bang for Your Buck title on wood | 3.8 | 2560 × 1440 |  |  |
| `ArcadeGames/BFYB_INTRO_BINK` | Sponsor badge under a crosshair | 13.4 | 2560 × 1440 | yes |  |
| `ArcadeGames/BFYB_LEVEL_01_INTRO` | Birds above a wooded valley | 14.9 | 2560 × 1440 | yes |  |
| `ArcadeGames/BFYB_LEVEL_SELECT_LOOP` | Level selection in a lodge with a fireplace | 15.9 | 1920 × 1080 |  |  |
| `ArcadeGames/JS_STARTUP_BINK_1440` | JoySystem logo on black | 6.6 | 1920 × 1080 | yes |  |
| `ArcadeGames/ST_LOADING_SCREEN_BINK` | Arcade loading screen in a red frame | 8.5 | 2560 × 1440 |  |  |
| `ArcadeGames/TJ_BODYREPAIR_INTRO_BINK_1440` | Body repair sequence with a wireframe arm | 26.6 | 2560 × 1440 | yes |  |
| `ArcadeGames/TJ_CRONOS_COLLECT_HIGH_BINK` | Bright purple rim for a high Cronos pickup | 2.8 | 1920 × 1080 |  |  |
| `ArcadeGames/TJ_CRONOS_COLLECT_LOW_BINK` | Faint purple rim for a low Cronos pickup | 2.8 | 1920 × 1080 |  |  |
| `ArcadeGames/TJ_CRONOS_COLLECT_MEDIUM_BINK` | Purple rim for a medium Cronos pickup | 2.8 | 1920 × 1080 |  |  |
| `ArcadeGames/TJ_ENEMY_HIT_BINK` | Turquoise flash when an enemy is hit | 2.8 | 1920 × 1080 |  |  |
| `ArcadeGames/TJ_INTRO_BINK_1440` | Blue anti-piracy warning with a tape counter | 12.4 | 2560 × 1440 | yes |  |
| `ArcadeGames/TJ_INTRO_JUSTLOGO_BINK_1440` | Time Jackers logo on a perspective grid | 4.1 | 2560 × 1440 | yes |  |
| `ArcadeGames/TJ_INTRO_REWOUND_BINK_1440` | Rewound tape with an anti-piracy warning | 24.4 | 2560 × 1440 | yes |  |
| `ArcadeGames/TJ_MENU_BINK_1440` | Time Jackers menu on a tilted monitor | 10.1 | 2560 × 1440 | yes |  |
| `ArcadeGames/TJ_PLAYER_HIT_BINK` | Red glow around the player's view on impact | 2.9 | 1920 × 1080 |  |  |
| `ArcadeGames/TJ_REWIND_TRANSITION_BINK` | Dark scan lines during rewind | 3.0 | 1920 × 1080 |  |  |
| `ArcadeGames/TJ_SHIPCRASH_BINK` | Ship diagram with a critical damage warning | 17.0 | 2560 × 1440 | yes |  |
| `ArcadeGames/TJ_TIMETRAVEL_SEQUENCE_BINK` | Time travel progress bar | 20.1 | 2560 × 1440 | yes |  |
| `ArcadeGames/TL_BOOT_1440` | Dark startup screen with a small icon | 20.0 | 2560 × 1440 | yes |  |
| `ArcadeGames/TL_CREDITS_DARK_BINK` | White credit line on black | 112.7 | 1920 × 1080 |  |  |
| `ArcadeGames/TL_CREDITS_LIGHT_BINK` | Black credit line on white | 112.7 | 1920 × 1080 |  |  |
| `ArcadeGames/TL_INTRO_BINK_1440` | Monochrome opening intertitle | 72.6 | 2560 × 1440 | yes | yes |
| `ArcadeGames/TL_TITLE_MENU_MAIN_BINK` | Tenebrae Lux lighthouse and cliffs | 9.9 | 2560 × 1440 |  |  |

## Screens in the world

| Name | What it shows | Seconds | Size | Sound | Subtitles |
|---|---|---|---|---|---|
| `design_content_exclusive/AIR_DRONE_WRKT` | Bodybuilder lifting weights | 28.7 | 1920 × 1080 | yes |  |
| `design_content_exclusive/AIR_HST_DATA_HACK_FAIL` | Data access failure screen during the heist | 5.4 | 1280 × 720 |  |  |
| `design_content_exclusive/AIR_HST_HACK_SUCC` | Successful access screen during the heist | 10.6 | 1280 × 720 |  |  |
| `design_content_exclusive/AIR_TAIL_HACK` | Lock screen of a phone | 4.1 | 720 × 1280 |  |  |
| `design_content_exclusive/BIL_PICK_IG14_LOOP` | Grassrivers machine, insert your card | 3.4 | 960 × 540 |  |  |
| `design_content_exclusive/BIL_PICK_IG14_OPEN` | Grassrivers machine, opening | 6.7 | 960 × 540 |  |  |
| `design_content_exclusive/BK04_APT_1_GGTV` | Red pattern on a television | 9.7 | 1280 × 720 |  |  |
| `design_content_exclusive/CLB_DEAL_TV_PAUSE` | Paused TV during the club deal | 4.0 | 1280 × 720 |  |  |
| `design_content_exclusive/CLB_EVI_FILE` | Club evidence file | 19.2 | 1920 × 1080 |  |  |
| `design_content_exclusive/CLB_EVI_VID_01` | Dante Fresh addresses DWNPLY in an evidence clip | 58.4 | 1920 × 1080 | yes | yes |
| `design_content_exclusive/CLB_EVI_VID_02` | Argument at a party in an evidence clip | 34.2 | 1920 × 1080 | yes | yes |
| `design_content_exclusive/CLB_EVI_VID_03` | Dante Fresh and the officers in an evidence clip | 32.8 | 1920 × 1080 | yes | yes |
| `design_content_exclusive/CLB_STEAL_TREAD_HACK` | Treadmill screen, scrambled | 36.3 | 2048 × 864 | yes |  |
| `design_content_exclusive/CLB_STEAL_TREAD_LOOP` | Treadmill screen, race track | 15.0 | 2048 × 864 |  |  |
| `design_content_exclusive/CLB_VIDEO_RF_SMASH_IG6` | Man filming himself at night | 22.2 | 540 × 960 | yes |  |
| `design_content_exclusive/COM_SFH_MVFN_JS_BOOT` | JoySystem startup in the safe house | 35.0 | 1280 × 720 | yes |  |
| `design_content_exclusive/COM_SFH_MVFN_JS_ST_SLCT` | JoySystem selection for ST | 5.0 | 1920 × 1080 | yes |  |
| `design_content_exclusive/COM_SFH_MVFN_JS_TL_LOOP` | Tenebrae Lux loop on JoySystem | 1.0 | 1280 × 720 | yes |  |
| `design_content_exclusive/COM_SFH_MVFN_JS_TL_SLCT` | Tenebrae Lux selection on JoySystem | 5.0 | 1920 × 1080 | yes |  |
| `design_content_exclusive/CSC_MLM_INITI_BNK1_VIDEO_CALL` | Video call for the MLM initiation | 108.3 | 1920 × 1080 |  |  |
| `design_content_exclusive/CSC_MLM_WRHS_BNK2_BLCNY` | Warehouse balcony clip with Cecilia's orders | 8.5 | 1280 × 720 | yes | yes |
| `design_content_exclusive/CSC_MLM_WRHS_BNK3_LOBBY` | Lobby display during the warehouse scene | 36.7 | 1920 × 1080 |  |  |
| `design_content_exclusive/CSC_STU_INTRO_INT_PROMO_AUDA_PITCH` | Audacity promotion pitch | 4.3 | 1920 × 1080 |  |  |
| `design_content_exclusive/CSC_STU_PARTY_PROJ_01` | DacityCoin price, 1 | 10.0 | 1024 × 1024 |  |  |
| `design_content_exclusive/CSC_STU_PARTY_PROJ_02` | DacityCoin price, 2 | 10.0 | 1024 × 1024 |  |  |
| `design_content_exclusive/CSC_STU_PARTY_PROJ_03` | DacityCoin price, the crash | 10.0 | 1024 × 1024 |  |  |
| `design_content_exclusive/CSC_STU_PARTY_PROJ_04` | DacityCoin price, error | 1.0 | 1024 × 1024 |  |  |
| `design_content_exclusive/CSC_STU_PARTY_TV_01` | DacityCoin price on television | 10.0 | 1280 × 720 |  |  |
| `design_content_exclusive/CSC_STU_PARTY_TV_02` | DacityCoin on television, error | 1.0 | 1280 × 720 |  |  |
| `design_content_exclusive/CSS_SKYMR_GLTC` | Vice-Dale water department logo, glitch | 4.0 | 720 × 405 |  |  |
| `design_content_exclusive/CSS_SKYMR_LOOP` | Vice-Dale water department logo | 4.0 | 720 × 405 |  |  |
| `design_content_exclusive/DTMKU_HYPNO` | Hypnotic effect | 1.2 | 1280 × 960 |  |  |
| `design_content_exclusive/IE_MRDR_ISLND` | Hooded person in the dark | 4.8 | 720 × 540 | yes |  |
| `design_content_exclusive/MA_MAR02_BKR_2_ALIEN` | Medical monitor with a pulse of 72 and a pressure of 120/80 | 15.0 | 1200 × 1000 | yes |  |
| `design_content_exclusive/MNY_CAR_SLS_FLR_LIVESTRM` | Livestream from a car showroom | 5.4 | 720 × 1280 |  |  |
| `design_content_exclusive/PUZZFAILE_ARCADE_NOISE` | Arcade puzzle with video noise | 5.0 | 640 × 480 | yes |  |
| `design_content_exclusive/PUZZFAILE_ARCADE_SLVD` | Solved arcade puzzle | 12.0 | 512 × 384 |  |  |
| `design_content_exclusive/PUZZZSUBSTN14_MLB` | Neon frame with stars | 10.0 | 960 × 720 |  |  |
| `design_content_exclusive/SB01_CLB_1_DMZ_MAIN` | Real Dimez banner on a club screen | 13.3 | 2048 × 720 |  |  |
| `design_content_exclusive/SB01_CLB_1_GEN_MAIN_BW` | Black and white club banner | 10.0 | 2048 × 720 | yes |  |
| `misc/MISC_V_SG18521_VIDEO` | Animated blue and pink characters outside a house | 44.0 | 720 × 1280 | yes | yes |
| `misc/MISC_V_SG3281_VIDEO` | Man and woman hugging, blurred | 5.0 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG3346_VIDEO` | Young man in a purple T-shirt with a bike | 22.5 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG3347_VIDEO` | Blurred view of the sky | 21.4 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG3408_VIDEO` | Couple on a porch | 10.0 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG3579_VIDEO` | Man in a pool | 30.9 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG3580_VIDEO` | Man in white sunglasses | 20.4 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG3581_VIDEO` | Dark garden at night | 20.2 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG3582_VIDEO` | Man looking at a small bag in a computer room | 17.0 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG3688_VIDEO` | Dance floor of a nightclub | 24.8 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG4831_VIDEO` | Dark clip | 14.1 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG4832_VIDEO` | Black clip | 41.0 | 720 × 1280 |  |  |
| `misc/MISC_V_SG4866_VIDEO` | Stone face in the trees | 33.6 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG4867_VIDEO` | Two friends on a boat | 16.7 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG4868_VIDEO` | Couple kissing a kitten | 10.0 | 1080 × 1920 |  |  |
| `misc/MISC_V_SG4869_VIDEO` | Woman in a cap filming herself | 19.2 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG5633_VIDEO` | Scrambled image of a man in a cap | 13.6 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG5634_VIDEO` | Someone moving, blurred | 47.6 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG5698_VIDEO` | White clip | 103.7 | 720 × 1280 | yes |  |
| `misc/MISC_V_SG5786_VIDEO` | Man aiming a rifle under a red light | 11.3 | 720 × 1280 | yes |  |
| `set_dressing/AP02B_TER_1` | Gold Autograph Aviation lettering | 5.0 | 1280 × 720 |  |  |
| `set_dressing/BILL_SPR_0256` | Green soda billboard, 256 variant | 12.0 | 512 × 256 |  |  |
| `set_dressing/BILL_SPR_0512` | Green soda billboard, 512 variant | 12.0 | 512 × 256 |  |  |
| `set_dressing/BILL_SPR_1024` | Green soda billboard, 1024 variant | 12.0 | 1024 × 512 |  |  |
| `set_dressing/BK04_LOBBY` | Golden light trails across a lobby display | 10.0 | 2048 × 468 | yes |  |
| `set_dressing/DISCOFJI_WNDW` | View above clouds through a simulated window | 10.0 | 512 × 512 |  |  |
| `set_dressing/DN02B_CLB_1_LOOP` | Multicoloured palm trees on a club banner | 12.0 | 2048 × 558 | yes |  |
| `set_dressing/DN02B_CLB_1_PLAY` | Bright playback symbols on a club banner | 30.0 | 2048 × 558 | yes |  |
| `set_dressing/DN03B_CLB_1_DJ` | Violet arcs behind the DJ | 12.0 | 2048 × 512 |  |  |
| `set_dressing/DN03B_CLB_1_MAIN` | Purple rings on the main club screen | 12.0 | 2048 × 1024 |  |  |
| `set_dressing/DN03B_CLB_1_OUTSIDE` | Violet lines on the outside display | 3.0 | 2048 × 512 |  |  |
| `set_dressing/DN03B_CLB_1_SMALL` | Nine1Nine Vice City logo in purple rings | 7.0 | 512 × 384 |  |  |
| `set_dressing/ERIS_ATRI` | Eris display, coloured shapes | 79.8 | 1407 × 1600 | yes |  |
| `set_dressing/FLEECA_DIGI` | Fleeca advert for AI banking | 15.0 | 1280 × 720 |  |  |
| `set_dressing/FLEECA_LOGO` | Fleeca Bank logo on green | 10.0 | 1280 × 720 |  |  |
| `set_dressing/FLEECA_POST` | House beside a Fleeca loan advert | 30.0 | 1280 × 720 |  |  |
| `set_dressing/NB24_GYM_2` | Black-and-white weight training scene | 39.9 | 1280 × 720 |  |  |
| `set_dressing/NM11_CSR_1_ENTR` | Red sports car on the road | 13.3 | 1635 × 720 | yes |  |
| `set_dressing/nm19_clb_1_TV_01` | Jack of Hearts poster for Seduction Saturdays | 6.0 | 1280 × 720 | yes |  |
| `set_dressing/nm19_clb_1_TV_02` | Jack of Hearts poster for Make It Rain Mondays | 6.0 | 1280 × 720 | yes |  |
| `set_dressing/nm19_clb_1_TV_03` | Crowned heart in the Jack of Hearts logo | 6.0 | 1280 × 720 | yes |  |
| `set_dressing/SB13_BAR_1_DJ` | Pink and orange pattern on a DJ panel | 16.7 | 1920 × 850 |  |  |
| `set_dressing/SB40_04_EXT_DAY` | Turquoise bands on the daytime facade | 36.0 | 1280 × 720 | yes |  |
| `set_dressing/SB40_04_EXT_NGHT` | Blue shapes on the nighttime facade | 60.0 | 1280 × 720 | yes |  |
| `set_dressing/SHOP_EV_CHARGE` | ReVolt America charging display at ten percent | 5.0 | 1024 × 768 |  |  |

## Full-screen effects

| Name | What it shows | Seconds | Size | Sound | Subtitles |
|---|---|---|---|---|---|
| `FFX/FFX_DirectionalAirPursuit01` | Blue light marking an aerial pursuit | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalAudio_Wave` | Concentric white sound waves | 3.0 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalAudio_WaveDisplace` | Blurred displacement rings for sound waves | 3.0 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalAudio_Witness_01` | Wavy rings marking a witness | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalAudio_WitnessDisplace_01` | Displacement of the witness rings | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalNearMiss_Close01` | Directional chevron for a close near miss, take 1 | 0.5 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalNearMiss_Close02` | Directional chevron for a close near miss, take 2 | 0.5 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalNearMiss_Close03` | Directional chevron for a close near miss, take 3 | 0.5 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalNearMiss_Far01` | Directional chevron for a far near miss, take 1 | 0.5 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalNearMiss_Far02` | Directional chevron for a far near miss, take 2 | 0.5 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalNearMiss_Far03` | Directional chevron for a far near miss, take 3 | 0.5 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalNearMiss_Medium01` | Directional chevron for a medium near miss, take 1 | 0.5 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalNearMiss_Medium02` | Directional chevron for a medium near miss, take 2 | 0.5 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalNearMiss_Medium03` | Directional chevron for a medium near miss, take 3 | 0.5 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalPedAnimal01` | Directional marker for an animal | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalPedCop01` | Directional marker for a police officer | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalPedGeneric01` | Generic pedestrian marker | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_DirectionalPedTaser01` | Directional stun gun marker | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_Equipment_BorescopeNoiseLoop` | Borescope video noise | 1.0 | 1920 × 1080 |  |  |
| `FFX/FFX_Equipment_BoroscopeScreenFX_LeftSide` | Left edge of the borescope view | 2.3 | 1920 × 1080 |  |  |
| `FFX/FFX_Equipment_BoroscopeScreenFX_RightSide` | Right edge of the borescope view | 2.3 | 1920 × 1080 |  |  |
| `FFX/FFX_Equipment_BoroscopeScreenFX_Top` | Upper edge of the borescope view | 2.3 | 1920 × 1080 |  |  |
| `FFX/FFX_Equipment_BoroscopeScreenFX_TopLeft` | Upper left of the borescope view | 2.3 | 1920 × 1080 |  |  |
| `FFX/FFX_Equipment_BoroscopeScreenFX_TopRight` | Upper right of the borescope view | 2.3 | 1920 × 1080 |  |  |
| `FFX/FFX_Equipment_ScreenNoiseLoop01` | Looping screen interference | 1.0 | 1920 × 1080 |  |  |
| `FFX/FFX_Game_ArcadeBuck_Blood01Light01` | Light blood spatters in the hunting game, take 1 | 2.0 | 1024 × 1024 |  |  |
| `FFX/FFX_Game_ArcadeBuck_Blood01Light02` | Light blood spatters in the hunting game, take 2 | 2.0 | 1024 × 1024 |  |  |
| `FFX/FFX_Game_ArcadeBuck_Blood01Light03` | Light blood spatters in the hunting game, take 3 | 2.0 | 1024 × 1024 |  |  |
| `FFX/FFX_Game_ArcadeBuck_Blood02Med01` | Moderate blood spatters in the hunting game, take 1 | 2.0 | 1024 × 1024 |  |  |
| `FFX/FFX_Game_ArcadeBuck_Blood02Med02` | Moderate blood spatters in the hunting game, take 2 | 2.0 | 1024 × 1024 |  |  |
| `FFX/FFX_Game_ArcadeBuck_Blood02Med03` | Moderate blood spatters in the hunting game, take 3 | 2.0 | 1024 × 1024 |  |  |
| `FFX/FFX_Game_ArcadeBuck_Blood03Heavy01` | Heavy blood spatters in the hunting game, take 1 | 2.0 | 1024 × 1024 |  |  |
| `FFX/FFX_Game_ArcadeBuck_Blood03Heavy02` | Heavy blood spatters in the hunting game, take 2 | 2.0 | 1024 × 1024 |  |  |
| `FFX/FFX_Game_ArcadeBuck_Blood03Heavy03` | Heavy blood spatters in the hunting game, take 3 | 2.0 | 1024 × 1024 |  |  |
| `FFX/FFX_Game_ArcadeIndie_FilmLoop` | Old film effect for the arcade game | 5.0 | 1920 × 1080 |  |  |
| `FFX/FFX_Game_ArcadeIndie_FilmLoop_Dust` | Film dust | 5.0 | 1920 × 1080 |  |  |
| `FFX/FFX_Game_ArcadeIndie_FilmLoop_Flicker` | Film flicker | 5.0 | 1920 × 1080 |  |  |
| `FFX/FFX_Game_ArcadeIndie_FilmLoop_Grain` | Film grain | 5.0 | 1920 × 1080 |  |  |
| `FFX/FFX_Game_ArcadeIndie_FilmLoop_Scratches` | Film scratches | 5.0 | 1920 × 1080 |  |  |
| `FFX/FFX_Game_ArcadeIndie_WhiteCircleIn` | White iris transition in | 10.0 | 1920 × 1080 |  |  |
| `FFX/FFX_Game_ArcadeIndie_WhiteCircleOut` | White iris transition out | 10.0 | 1920 × 1080 |  |  |
| `FFX/FFX_Game_ArcadeShooter_RewindLoop` | Shooter rewind effect | 2.0 | 1920 × 1080 |  |  |
| `FFX/FFX_MeditationAura00` | Meditation aura 00 | 5.0 | 1024 × 1024 |  |  |
| `FFX/FFX_MeditationAura01` | Meditation aura 01 | 5.0 | 1024 × 1024 |  |  |
| `FFX/FFX_MeditationAura02` | Meditation aura 02 | 5.0 | 1024 × 1024 |  |  |
| `FFX/FFX_MeditationAura03` | Meditation aura 03 | 5.0 | 1024 × 1024 |  |  |
| `FFX/FFX_MeditationAura04` | Meditation aura 04 | 5.0 | 1024 × 1024 |  |  |
| `FFX/FFX_MeditationAura05` | Meditation aura 05 | 5.0 | 1024 × 1024 |  |  |
| `FFX/FFX_MeditationAura06` | Meditation aura 06 | 5.0 | 1024 × 1024 |  |  |
| `FFX/FFX_MeditationAura07` | Meditation aura 07 | 5.0 | 1024 × 1024 |  |  |
| `FFX/FFX_MeditationAura08` | Meditation aura 08 | 5.0 | 1024 × 1024 |  |  |
| `FFX/FFX_MeditationAura09` | Meditation aura 09 | 5.0 | 1024 × 1024 |  |  |
| `FFX/FFX_PIP_Scanning_Mask` | Picture-in-picture scan mask | 2.7 | 1080 × 1080 |  |  |
| `FFX/FFX_PoliceHeli01` | Police helicopter indicator | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_PoliceHeliAudio01` | Sound marker for the police helicopter | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_PoliceHeliAudio01Displace` | Displacement of the helicopter sound marker | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_PoliceLightLoop01` | Looping police lights | 5.0 | 512 × 512 |  |  |
| `FFX/FFX_TransitionLightLeak01` | Light leak transition 1 | 0.5 | 1920 × 1080 |  |  |
| `FFX/FFX_TransitionLightLeak02` | Light leak transition 2 | 0.5 | 1920 × 1080 |  |  |
| `FFX/FFX_Wipe_BlackClearUp` | Upward wipe from black to clear | 0.5 | 1920 × 1080 |  |  |
| `FFX/FFX_Wipe_ClearBlackUp` | Upward wipe from clear to black | 0.5 | 1920 × 1080 |  |  |

## Story

| Name | What it shows | Seconds | Size | Sound | Subtitles |
|---|---|---|---|---|---|
| `CCTV/BAN_FINAL_INT_KARIM` | Security monitor with a grid of live feeds and offline views | 8.7 | 1280 × 720 |  |  |
| `CCTV/CLB_EVI_BNK4_ACTION` | Club evidence on CCTV, action | 22.1 | 1920 × 1080 | yes |  |
| `CCTV/CLB_EVI_BNK4_INTRO` | Club evidence on CCTV, opening | 1.3 | 1280 × 720 | yes |  |
| `CCTV/CLB_EVI_BNK4_OUTRO` | Club evidence on CCTV, ending | 1.0 | 1280 × 720 | yes |  |
| `CCTV/CLB_TWR_RAID` | Tower raid surveillance clip | 15.0 | 1280 × 720 |  |  |
| `CCTV/CMP_SAFEH_ACTION` | Safe house surveillance, action | 8.3 | 1280 × 720 | yes |  |
| `CCTV/CMP_SAFEH_INTRO` | Safe house surveillance, opening | 5.0 | 1280 × 720 | yes |  |
| `CCTV/CMP_SAFEH_OUTRO` | Safe house surveillance, ending | 5.0 | 1280 × 720 | yes |  |
| `CCTV/CSS_SURCD_CCTV` | Field on a security camera | 25.0 | 1920 × 1080 | yes |  |
| `CCTV/CSS_SURCD_CCTV_HURRICANE` | Field and tractor in a storm | 33.6 | 1920 × 1080 | yes |  |
| `CCTV/CSS_SURCD_CCTV_WINDY` | Field in the wind | 25.0 | 1920 × 1080 | yes |  |
| `CCTV/DTMKU_EXIT_01` | Person at a red door, security camera | 6.4 | 960 × 720 | yes |  |
| `CCTV/DTMKU_EXIT_02` | Red door, security camera | 0.4 | 960 × 720 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_01` | Opening credits, black | 7.2 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_02` | Opening credits sequence 02 | 4.2 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_03` | Opening credits sequence 03 | 8.5 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_04A` | Opening credits sequence 04A | 2.8 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_04B` | Opening credits sequence 04B | 2.8 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_05` | Opening credits sequence 05 | 8.8 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_06` | Opening credits sequence 06 | 4.3 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_07` | Opening credits sequence 07 | 4.3 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_08` | Opening credits sequence 08 | 8.5 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_09` | Opening credits sequence 09 | 35.3 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_10` | Opening credits sequence 10 | 2.7 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_11` | Opening credits sequence 11 | 2.4 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_12` | Opening credits sequence 12 | 2.4 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_13` | Opening credits sequence 13 | 2.4 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_14` | Opening credits sequence 14 | 2.4 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_15` | Opening credits sequence 15 | 2.9 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_16A` | Opening credits sequence 16A | 2.8 | 2560 × 1440 | yes |  |
| `Credits/INTRO_MGFX_SEQUENCE_16B` | Opening credits sequence 16B | 2.8 | 2560 × 1440 | yes |  |
| `Credits/OUTRO_MGFX_SEQUENCE_1SEC` | One-second end credit | 1.0 | 2560 × 1440 | yes |  |
| `cutscene_exclusive/AIR_DRONE_EXT_BNK1_01` | Woman filming herself, 1 | 9.8 | 1920 × 1080 |  |  |
| `cutscene_exclusive/AIR_DRONE_EXT_BNK1_02` | Woman filming herself, 2 | 16.0 | 1920 × 1080 |  |  |
| `cutscene_exclusive/AIR_DRONE_EXT_BNK1_03` | Woman filming herself, 3 | 3.6 | 1920 × 1080 |  |  |
| `cutscene_exclusive/AIR_FINAL_MCS10_VAN_REGROUP_VOICE_ALTERING` | Voice changer in the van scene | 28.1 | 540 × 960 | yes |  |
| `cutscene_exclusive/AIR_FINALE_WATCH_CCTV` | Hostages on a security camera | 3.7 | 1920 × 1080 |  |  |
| `cutscene_exclusive/AIR_GANG_INT` | Photos of bodybuilders | 16.6 | 720 × 1280 |  |  |
| `cutscene_exclusive/AIR_SCOPE_OUTRO_CS` | Phone camera in the dark | 1.8 | 540 × 960 |  |  |
| `cutscene_exclusive/AIR_TAIL_INT` | Computer code on a screen | 2.2 | 1280 × 720 |  |  |
| `cutscene_exclusive/AIR_TRAIN_INT_PHONE` | Pictures on the phone | 3.6 | 540 × 960 |  |  |
| `cutscene_exclusive/AIR_TRAIN_INT_PHONE_01` | Pictures on the phone, 1 | 3.6 | 540 × 960 |  |  |
| `cutscene_exclusive/AIR_TRAIN_INT_PHONE_02` | Pictures on the phone, 2 | 5.5 | 540 × 960 |  |  |
| `cutscene_exclusive/AIR_TRAIN_INT_SLIDE` | A bodybuilder's page on a computer | 83.3 | 1920 × 1080 |  |  |
| `cutscene_exclusive/BAN_FINAL_BRSC` | View through a borescope | 7.7 | 1920 × 1080 |  |  |
| `cutscene_exclusive/BIL_CONFR_INT_CS_LUCIA_JASON_ACCOUNTSFROZEN` | Lucia and Jason's frozen accounts notice | 18.3 | 540 × 960 |  |  |
| `cutscene_exclusive/BIL_CONFR_MCS1_LUCIA_CALLS_ANDREA` | Lucia's outgoing call with Andrea's portrait | 25.6 | 540 × 960 | yes |  |
| `cutscene_exclusive/BIL_CONFR_MCS6_FABRIC_TEXTURE` | Fabric texture insert | 0.6 | 2560 × 1440 |  |  |
| `cutscene_exclusive/BIL_PENT_BNK2_WANTED` | Weazel News, opening | 18.2 | 1920 × 1080 | yes |  |
| `cutscene_exclusive/BIL_PENT_BNK3_COP` | Weazel News, Captain Mendez runs for office | 7.4 | 2560 × 1440 |  |  |
| `cutscene_exclusive/BIL_PENT_BNK_FRIEND_FILES_01` | Friend files on screen 1 | 7.8 | 1920 × 1080 |  |  |
| `cutscene_exclusive/BIL_PENT_BNK_FRIEND_FILES_02` | Friend files on screen 2 | 4.9 | 1920 × 1080 |  |  |
| `cutscene_exclusive/BIL_PENT_BNK_FRIEND_FILES_03` | Friend files on screen 3 | 3.1 | 1920 × 1080 |  |  |
| `cutscene_exclusive/BIL_PENT_BNK_FRIEND_FILES_04` | Friend files on screen 4 | 3.2 | 1920 × 1080 |  |  |
| `cutscene_exclusive/BIL_PENT_MCS2_CONFRON_CAL` | Computer full of error messages | 7.2 | 1920 × 1080 |  |  |
| `cutscene_exclusive/BIL_PENT_MCS2_CONFRON_HARD` | Copying files on a computer | 9.5 | 1920 × 1080 |  |  |
| `cutscene_exclusive/BIL_PENT_MCS36_MOTEL_PHONE` | Bank message, 2,500,000 dollars sent | 15.7 | 720 × 1280 |  |  |
| `cutscene_exclusive/BIL_PENT_MCS44_BNK_01` | Family photo | 19.0 | 1024 × 769 |  |  |
| `cutscene_exclusive/BIL_PENT_SENATOR` | Weazel News, Camila Fuentes changes her tune | 7.9 | 2560 × 1440 |  |  |
| `cutscene_exclusive/BIL_PRECI_BNK1_LIVE` | Live feed from the precinct 1 | 5.1 | 1920 × 1080 |  |  |
| `cutscene_exclusive/BIL_PRECI_BNK2_LIVE` | Live feed from the precinct 2 | 1.0 | 1920 × 1080 |  |  |
| `cutscene_exclusive/BIL_WHEEL_NEWS_WZL` | Weazel News logo | 46.1 | 1920 × 1080 | yes |  |
| `cutscene_exclusive/CLB_CATCH_INT_DRE_PHONE` | Call from an unknown number | 21.3 | 1080 × 1920 |  |  |
| `cutscene_exclusive/CLB_HELI_BNK1_KIDNAP_VIDEO_CALL_DAY` | Kidnapping video call by day | 20.4 | 720 × 1280 |  |  |
| `cutscene_exclusive/CLB_HELI_BNK1_KIDNAP_VIDEO_CALL_NIGHT` | Kidnapping video call by night | 23.2 | 720 × 1280 |  |  |
| `cutscene_exclusive/CLB_STEAL_MCS1_BUDDY_SHOWS_VIDEO_TMI_PHONE` | Buddy shows a clip on a phone | 3.9 | 720 × 1280 |  |  |
| `cutscene_exclusive/CLB_VIDEO_PHONE` | Phone camera, night street | 5.0 | 540 × 960 |  |  |
| `cutscene_exclusive/CLB_VIDEO_RF_SMASH` | Street filmed at night | 4.8 | 540 × 960 |  |  |
| `cutscene_exclusive/CLB_VIDEO_RF_SMASH_FULLSCREEN` | Man in a tank top filming himself | 46.5 | 540 × 960 |  |  |
| `cutscene_exclusive/CLB_VIDEO_SPRAY` | Purple spray paint | 1.4 | 1920 × 1080 |  |  |
| `cutscene_exclusive/COA_DOG_EXT_PHONECALL` | Call from Vinny | 10.0 | 540 × 960 |  |  |
| `cutscene_exclusive/COA_RAID_BNK1_SEN_CALL` | Video call with the senator | 59.6 | 1280 × 720 |  |  |
| `cutscene_exclusive/COM_SFH_MVFN_JS_ST_SCRLL` | JoySystem menu, Space Monkey | 3.3 | 1280 × 720 | yes |  |
| `cutscene_exclusive/COM_SFH_MVFN_TV_01` | Street Trash III, the video game, 1 | 1.2 | 1280 × 720 |  |  |
| `cutscene_exclusive/COM_SFH_MVFN_TV_02` | Street Trash III, the video game, 2 | 2.0 | 1920 × 1080 |  |  |
| `cutscene_exclusive/COM_SFH_MVFN_TV_03` | Street Trash III, the video game, 3 | 0.9 | 1920 × 1080 |  |  |
| `cutscene_exclusive/COM_SFH_MVFN_TV_04` | Street Trash III, title screen | 1.8 | 1920 × 1080 | yes |  |
| `cutscene_exclusive/COM_SFH_MVFN_TV_05` | Street Trash III, the video game, 5 | 2.0 | 1920 × 1080 |  |  |
| `cutscene_exclusive/CSC_MLM_WRHS_BNK1_FRIEND_HOSTAGE` | Friend held hostage in the warehouse scene | 82.2 | 1920 × 1080 |  |  |
| `cutscene_exclusive/CSC_MLM_WRHS_BNK5_EXT` | Exterior warehouse insert | 10.2 | 1920 × 1080 |  |  |
| `cutscene_exclusive/CSC_MLM_WRHS_MCS2_CEO_REVEAL_FACE` | CEO face reveal | 10.1 | 1920 × 1080 |  |  |
| `cutscene_exclusive/CSC_STU_STADM_EXT_SNPMTC` | Stadium Snapmatic post | 2.4 | 540 × 960 | yes |  |
| `cutscene_exclusive/CSC_STU_STADM_WNDW` | Plan drawn by hand on a window | 13.3 | 1024 × 1137 |  |  |
| `cutscene_exclusive/CSS_SURCD_AUD_DONE` | Audio interface after completion | 10.0 | 1280 × 720 |  |  |
| `cutscene_exclusive/CSS_SURCD_AUD_WORK` | Audio interface during work | 10.0 | 1280 × 720 |  |  |
| `cutscene_exclusive/CSS_SURCD_POD` | Podcast insert | 10.0 | 1280 × 720 |  |  |
| `cutscene_exclusive/CSS_SURCD_SONG_DONE` | Completed song on screen | 10.0 | 1280 × 720 |  |  |
| `cutscene_exclusive/CSS_SURCD_SONG_WORK` | Song in progress on screen | 10.0 | 1280 × 720 |  |  |
| `cutscene_exclusive/CSS_UFOAES_WRMHL` | Wormhole effect in the UFO sequence | 10.0 | 2048 × 2048 |  |  |
| `cutscene_exclusive/INT_BANK_BNK1_PHONE` | Baby with a ball | 10.0 | 720 × 1280 | yes |  |
| `cutscene_exclusive/INT_CHASE_RADAR` | Sea chart with a radar | 2.1 | 1280 × 720 |  |  |
| `cutscene_exclusive/INT_PROLO_INT_PHONE` | Ryde Me, driver account suspended | 5.0 | 720 × 1280 | yes |  |
| `cutscene_exclusive/MNY_ESCRT_INT_STRM_01` | Live show of a player, 1 | 6.3 | 1280 × 720 | yes |  |
| `cutscene_exclusive/MNY_ESCRT_INT_STRM_02` | Live show of a player, 2 | 1.0 | 1280 × 720 | yes |  |
| `cutscene_exclusive/MNY_KIDNAP_TBLT` | War game on a tablet | 24.8 | 1280 × 720 | yes |  |
| `cutscene_exclusive/MTL_CONT_BNK1_SOLO_DANCE` | Dancer under a neon sign | 3.8 | 540 × 960 |  |  |
| `cutscene_exclusive/PUZZTH_PROJECTOR` | Projection for the PUZZTH puzzle | 35.5 | 1920 × 1080 |  |  |
| `cutscene_exclusive/ROB_VEH_EXT_RS1_P1_A` | Pictures of a truck in a message, 1 | 14.3 | 720 × 1280 | yes |  |
| `cutscene_exclusive/ROB_VEH_EXT_RS1_P1_B` | Pictures of a truck in a message, 2 | 14.3 | 720 × 1280 | yes |  |
| `cutscene_exclusive/SOFT_MSC_MAIN` | Music software main screen | 10.0 | 1280 × 720 |  |  |
| `cutscene_exclusive/SOFT_MSC_MIX` | Music software mixing screen | 10.0 | 1280 × 720 |  |  |
| `Stinger/RSG_STINGER` | Opening animation with green ornamental artwork | 15.0 | 3840 × 2160 | yes |  |
