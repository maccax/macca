# Vehicles

The 327 vehicles of the game, by the name that [CreateVehicle](functions/CreateVehicle.md) takes. The top speed is in km/h, the sprint in seconds from 0 to 97 km/h, both read in the files of the game; the four marks, on 1,000,
are those its menus show. A script reads the same list with [GetModelCatalog](functions/GetModelCatalog.md).

```lua
-- client: a sports car in front of me
CreateThread(function()
    local car = CreateVehicle('cypher', GetEntityCoords(PlayerPedId()) + vector3(0.0, 5.0, 0.5), 0.0, true)
    SetPedIntoVehicle(PlayerPedId(), car, -1)
end)
```

## Sedan

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `animus` | Animus | Obey | 4 | 175 | 6.0 | 464 | 570 | 622 | 441 |
| `arcturus` | '93 Arcturus | Dundreary | 2 | 177 | 8.1 | 478 | 500 | 493 | 362 |
| `asterope2` | Asterope GZ | Karin | 4 | 168 | 9.2 | 446 | 453 | 498 | 348 |
| `bogan` | Bogan | Bravado | 4 | 163 | 10.4 | 423 | 413 | 516 | 334 |
| `buffalo6` | '19 Buffalo | Bravado | 4 | 211 | 4.2 | 550 | 641 | 616 | 472 |
| `chavosxs` | Chavos XS | Dinka | 4 | 184 | 7.0 | 527 | 575 | 558 | 399 |
| `cometretro` | '88 Comet | Pfister | 2 | 209 | 4.5 | 624 | 643 | 658 | 622 |
| `dominatorbuggy` | '67 Dominator Buggy | Vapid | 2 | 181 | 5.6 | 507 | 615 | 562 | 356 |
| `dominatorclassic` | '65 Dominator | Vapid | 2 | 184 | 5.7 | 516 | 565 | 513 | 373 |
| `emperor` | '85 Emperor | Albany | 4 | 143 | 12.7 | 339 | 309 | 502 | 278 |
| `greta` | Greta | BF | 4 | 166 | 8.6 | 431 | 478 | 566 | 417 |
| `grouse` | '92 Grouse | Willard | 4 | 161 | 10.7 | 412 | 383 | 513 | 318 |
| `impaler5` | '95 Impaler SZ | Declasse | 4 | 172 | 7.8 | 454 | 482 | 596 | 387 |
| `intruder` | Intruder | Karin | 4 | 194 | 6.0 | 552 | 589 | 522 | 386 |
| `jugular` | Jugular | Ocelot | 4 | 220 | 3.7 | 665 | 738 | 652 | 583 |
| `lowline` | Lowline | Vapid | 4 | 182 | 6.3 | 490 | 563 | 604 | 458 |
| `mambagt` | '64 Mamba GT | Declasse | 2 | 226 | 4.0 | 699 | 720 | 591 | 638 |
| `meritlx` | '20 Impaler | Declasse | 4 | 174 | 7.3 | 464 | 533 | 562 | 398 |
| `parkland` | '71 Parkland | Declasse | 4 | 148 | 10.3 | 358 | 336 | 497 | 323 |
| `patriot3` | '92 Patriot | Mammoth | 5 | 144 | 12.7 | 253 | 186 | 481 | 276 |
| `pmp700` | PMP 700 | Schyster | 4 | 200 | 4.9 | 586 | 648 | 541 | 432 |
| `primo` | Primo | Albany | 4 | 159 | 9.7 | 407 | 416 | 460 | 306 |
| `schafters` | Schafter S | Benefactor | 4 | 180 | 6.2 | 490 | 572 | 642 | 447 |
| `schutzen` | Schutzen | Benefactor | 2 | 222 | 4.0 | 675 | 717 | 645 | 598 |
| `sentinelclassic2` | '85 Sentinel | Übermacht | 2 | 176 | 7.9 | 471 | 492 | 529 | 420 |
| `stallion` | '68 Stallion | Classique | 2 | 193 | 5.6 | 554 | 572 | 538 | 373 |
| `stanier` | '98 Stanier | Vapid | 4 | 172 | 8.7 | 453 | 463 | 567 | 403 |
| `stanierg2` | Stanier G2 | Vapid | 4 | 172 | 8.4 | 454 | 472 | 590 | 421 |
| `tailgater2` | Tailgater S | Obey | 4 | 179 | 5.9 | 483 | 596 | 620 | 447 |
| `transgressor` | '67 Transgressor | Sirius | 2 | 171 | 7.4 | 450 | 510 | 509 | 331 |
| `vstr` | V-STR | Albany | 4 | 220 | 4.0 | 701 | 726 | 578 | 455 |
| `willard` | Transient | Willard | 4 | 177 | 7.8 | 481 | 524 | 542 | 394 |
| `woodland` | '85 Woodland | Schyster | 4 | 154 | 10.4 | 389 | 343 | 497 | 338 |
| `wymankitcar` | Kit Car | Reynolds | 2 | 156 | 9.2 | 604 | 653 | 645 | 555 |

## SUV

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `aleutian` | Aleutian | Vapid | 4 | 168 | 7.1 | 436 | 512 | 578 | 436 |
| `allander` | Allander | Karin | 4 | 152 | 9.3 | 369 | 445 | 641 | 395 |
| `astron` | Astron | Pfister | 4 | 191 | 4.5 | 530 | 659 | 639 | 515 |
| `baller2` | Baller | Gallivanter | 4 | 188 | 5.5 | 518 | 622 | 603 | 447 |
| `baller8` | Baller ST-D | Gallivanter | 4 | 191 | 5.5 | 536 | 647 | 626 | 428 |
| `cavalcade3` | Cavalcade XL | Albany | 4 | 178 | 6.0 | 477 | 584 | 630 | 429 |
| `dorado` | Dorado | Bravado | 4 | 154 | 11.2 | 378 | 363 | 540 | 313 |
| `granger` | Granger | Declasse | 4 | 151 | 10.1 | 368 | 409 | 570 | 373 |
| `granger3600lx` | Granger 3600LX | Declasse | 4 | 161 | 8.8 | 402 | 451 | 582 | 385 |
| `gresleyxt` | Gresley XT | Bravado | 4 | 169 | 6.3 | 439 | 560 | 637 | 404 |
| `hellion` | '95 Hellion | Annis | 2 | 138 | 12.6 | 317 | 344 | 513 | 308 |
| `jubilee` | Jubilee | Buckingham | 4 | 186 | 5.7 | 540 | 618 | 693 | 449 |
| `landstalker2` | Landstalker XL | Dundreary | 4 | 165 | 8.1 | 442 | 522 | 582 | 399 |
| `marshall` | Marshall | Vapid | 4 | 143 | 9.8 | 337 | 411 | 506 | 274 |
| `mesa` | Mesa | Canis | 4 | 170 | 6.7 | 445 | 546 | 559 | 328 |
| `montagnexl` | Montagne XL | Vapid | 4 | 155 | 11.2 | 381 | 378 | 552 | 351 |
| `reblagts` | Rebla GTS | Übermacht | 4 | 177 | 5.9 | 472 | 586 | 590 | 451 |
| `toros` | Toros | Pegassi | 4 | 206 | 4.0 | 605 | 710 | 673 | 477 |
| `xls` | XLS | Benefactor | 4 | 165 | 7.2 | 441 | 536 | 587 | 425 |

## Pickup

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `bison` | Bison | Bravado | 4 | 165 | 8.6 | 421 | 467 | 622 | 384 |
| `bison3800` | Bison 3800 | Bravado | 4 | 150 | 9.4 | 358 | 412 | 565 | 334 |
| `bison4` | '95 Bison 900 | Bravado | 2 | 155 | 8.8 | 383 | 421 | 512 | 279 |
| `bison900` | '95 Bison 900 | Bravado | 2 | 163 | 8.5 | 438 | 486 | 534 | 321 |
| `bobcatxl` | '84 Bobcat XL | Declasse | 2 | 165 | 8.4 | 425 | 473 | 529 | 323 |
| `caracara4x4` | Caracara 4x4 | Vapid | 4 | 165 | 7.7 | 424 | 519 | 558 | 331 |
| `contender` | Contender | Karin | 4 | 172 | 6.3 | 451 | 560 | 586 | 347 |
| `crawler` | '82 Crawler | Canis | 2 | 126 | 15.9 | 276 | 309 | 522 | 333 |
| `declasse500` | '55 Bobcat 500 | Declasse | 2 | 134 | 16.2 | 308 | 267 | 534 | 315 |
| `dubsta` | Dubsta | Benefactor | 4 | 160 | 7.2 | 477 | 556 | 589 | 398 |
| `ganado` | '70 Ganado | Vapid | 2 | 176 | 6.6 | 478 | 536 | 582 | 362 |
| `kamacho` | Kamacho | Canis | 4 | 154 | 8.9 | 380 | 479 | 565 | 348 |
| `montagnepu` | Montagne Pickup | Vapid | 4 | 136 | 9.6 | 354 | 433 | 570 | 385 |
| `picador` | '72 Picador | Declasse | 2 | 186 | 7.6 | 512 | 489 | 534 | 348 |
| `rancher` | '86 Rancher | Declasse | 2 | 138 | 13.4 | 318 | 313 | 523 | 311 |
| `rebel` | '84 Rebel | Karin | 2 | 156 | 9.0 | 385 | 442 | 514 | 340 |
| `reclaimer` | Reclaimer | Vapid | 4 | 161 | 7.1 | 430 | 552 | 570 | 357 |
| `reclaimerclassic` | '70 Reclaimer | Vapid | 2 | 120 | 16.2 | 268 | 252 | 471 | 298 |
| `riata` | Riata | Vapid | 5 | 171 | 6.1 | 449 | 577 | 524 | 380 |
| `riataclassic` | '70 Riata | Vapid | 2 | 128 | 16.8 | 282 | 264 | 499 | 327 |
| `sandking_4dr` | Sandking XL | Vapid | 4 | 151 | 8.8 | 365 | 435 | 553 | 343 |
| `sandkingxt` | Sandking XT | Vapid | 4 | 149 | 8.8 | 361 | 433 | 565 | 306 |
| `walton` | '81 Walton | Declasse | 2 | 139 | 11.5 | 381 | 386 | 537 | 366 |
| `yosemite1500` | Yosemite 1500 | Declasse | 2 | 169 | 8.7 | 438 | 457 | 544 | 377 |

## Muscle car

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `buccaneer` | '65 Buccaneer | Albany | 2 | 165 | 8.3 | 429 | 416 | 466 | 324 |
| `chino` | '65 Chino | Dundreary | 2 | 158 | 8.5 | 399 | 424 | 480 | 332 |
| `deviant` | '72 Deviant | Schyster | 2 | 185 | 6.4 | 515 | 527 | 558 | 378 |
| `dominator` | Dominator | Vapid | 2 | 196 | 5.7 | 561 | 603 | 571 | 441 |
| `dominator9` | Dominator GT | Vapid | 2 | 212 | 4.7 | 632 | 687 | 649 | 573 |
| `gauntlet4` | Gauntlet Hellfire | Bravado | 2 | 250 | 3.3 | 789 | 787 | 669 | 573 |
| `gauntlet5` | '69 Gauntlet Custom | Bravado | 2 | 192 | 7.0 | 536 | 503 | 541 | 360 |
| `golfcarthotrod` | '32 Golfer | Vapid | 1 | 58 |  |  |  |  |  |
| `hustler` | '32 Hustler | Vapid | 2 | 138 | 16.4 | 321 | 277 | 430 | 332 |
| `impaler6` | '80 Impaler | Declasse | 4 | 162 | 8.8 | 416 | 407 | 518 | 349 |
| `montagne` | Montagne | Vapid | 4 | 185 | 6.2 | 404 | 467 | 632 | 408 |
| `phoenix` | '77 Phoenix | Imponte | 2 | 166 | 8.0 | 436 | 478 | 538 | 339 |
| `ruiner` | '82 Ruiner | Imponte | 2 | 173 | 8.4 | 459 | 466 | 528 | 379 |
| `slamvan` | '56 Slamvan | Vapid | 2 | 139 | 13.2 | 327 | 319 | 521 | 322 |
| `yosemite` | '67 Yosemite | Declasse | 2 | 151 | 10.0 | 373 | 355 | 510 | 344 |

## Coupe

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `cypher` | Cypher | Übermacht | 2 | 216 | 4.1 | 659 | 725 | 646 | 494 |
| `devanity` | '59 Devanity | Albany | 2 | 170 | 8.4 | 449 | 459 | 560 | 328 |
| `dominator7` | Dominator ASP | Vapid | 2 | 199 | 5.3 | 574 | 622 | 595 | 466 |
| `drafter` | 8F Drafter | Obey | 2 | 191 | 4.7 | 535 | 664 | 640 | 507 |
| `fr36` | FR36 | Fathom | 2 | 192 | 5.7 | 533 | 580 | 579 | 424 |
| `lasso` | '90 Lasso | Willard | 2 | 176 | 8.2 | 477 | 493 | 556 | 373 |
| `penumbra` | Penumbra | Maibatsu | 2 | 191 | 6.7 | 538 | 579 | 568 | 426 |
| `penumbraff` | '97 Penumbra FF | Maibatsu | 2 | 186 | 6.8 | 516 | 557 | 568 | 442 |
| `sugoi` | Sugoi | Dinka | 4 | 183 | 6.3 | 507 | 582 | 600 | 436 |
| `sungrazer` | '61 Sungrazer | Sirius | 2 | 150 | 10.0 | 367 | 365 | 522 | 340 |
| `vectre` | Vectre | Emperor | 2 | 190 | 4.7 | 574 | 651 | 637 | 501 |
| `vigero3` | Vigero ZX Convertible | Declasse | 2 | 219 | 4.6 | 666 | 685 | 663 | 546 |
| `windsor2` | Windsor Drop | Buckingham | 2 | 204 | 4.7 | 610 | 692 | 648 | 470 |
| `zion2` | APOC | Übermacht | 2 | 179 | 6.8 | 483 | 543 | 595 | 432 |

## Sports car

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `banshee` | Banshee | Bravado | 2 | 207 | 5.3 | 607 | 634 | 657 | 588 |
| `buffalo` | '07 Buffalo | Bravado | 4 | 188 | 6.8 | 526 | 541 | 531 | 435 |
| `carbonizzare` | Carbonizzare | Grotti | 2 | 211 | 3.9 | 636 | 719 | 660 | 605 |
| `comet7` | Comet S2 | Pfister | 2 | 245 | 3.1 | 781 | 803 | 721 | 723 |
| `coquette` | Coquette | Invetero | 2 | 208 | 4.5 | 613 | 685 | 650 | 558 |
| `coquette4` | Coquette D10 | Invetero | 2 | 230 | 3.7 | 709 | 757 | 726 | 653 |
| `elegy` | '90 Elegy | Annis | 2 | 189 | 5.3 | 559 | 642 | 643 | 487 |
| `futo` | '85 Futo | Karin | 2 | 166 | 9.0 | 432 | 458 | 496 | 353 |
| `growler` | Growler | Pfister | 2 | 190 | 5.8 | 545 | 614 | 629 | 657 |
| `neon` | Neon | Pfister | 4 | 230 | 3.0 | 714 | 750 | 683 | 597 |
| `paragon` | Paragon | Ascot | 2 | 212 | 4.0 | 626 | 727 | 707 | 584 |
| `schafter3` | Schafter V12 | Benefactor | 4 | 203 | 4.4 | 600 | 666 | 594 | 456 |
| `sultan` | Sultan | Emperor | 4 | 179 | 5.6 | 500 | 618 | 568 | 449 |

## Sports classic

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `cheetah2` | '95 Cheetah | Grotti | 2 | 220 | 5.6 | 666 | 597 | 647 | 655 |
| `coquette2` | '64 Coquette | Invetero | 2 | 201 | 6.0 | 593 | 576 | 541 | 337 |
| `hermes` | '50 Hermes | Albany | 2 | 192 | 5.8 | 554 | 615 | 522 | 389 |
| `infernus2` | '96 Infernus | Pegassi | 2 | 231 | 3.9 | 717 | 736 | 692 | 665 |
| `manana` | '77 Manana | Albany | 2 | 153 | 9.9 | 379 | 366 | 553 | 350 |
| `stanier55` | '55 Stanier | Vapid | 2 | 155 | 10.8 | 391 | 377 | 483 | 326 |
| `tulip` | '72 Tulip | Declasse | 4 | 177 | 7.5 | 508 | 485 | 551 | 337 |
| `tulip2` | '78 Tulip M-100 | Declasse | 2 | 153 | 9.9 | 377 | 375 | 547 | 326 |
| `vamos` | '74 Vamos | Declasse | 2 | 169 | 8.6 | 445 | 399 | 506 | 334 |

## Super car

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `emerus` | Emerus | Progen | 2 | 260 | 2.9 | 833 | 832 | 844 | 846 |
| `furia` | Furia | Piccia | 2 | 249 | 2.8 | 786 | 824 | 737 | 735 |
| `italirsx` | Itali RSX | Grotti | 2 | 244 | 2.6 | 759 | 816 | 780 | 707 |
| `tempesta` | Tempesta | Pegassi | 2 | 256 | 2.8 | 769 | 784 | 754 | 700 |
| `thrax` | Thrax | Truffade | 2 | 276 | 2.4 | 880 | 865 | 794 | 753 |
| `vitello` | Vitello | Pegassi | 2 | 257 | 2.8 | 822 | 850 | 760 | 822 |
| `zorrusso` | Zorrusso | Granforma | 2 | 240 | 3.5 | 758 | 782 | 744 | 711 |

## Off-road

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `bandito` | '77 Bandito | BF | 1 | 145 | 5.9 | 362 | 605 | 552 | 359 |
| `bfinjection4` | '73 Injection | BF | 2 | 181 | 5.7 | 507 | 607 | 554 | 397 |
| `blazer4` | Street Blazer | Nagasaki | 2 | 127 | 7.5 | 287 | 543 | 606 | 346 |
| `guardiantx2` | Guardian TX2 | Vapid | 4 | 121 | 20.5 | 263 | 217 | 498 | 264 |
| `outlaw` | Outlaw | Mer-Can | 2 | 144 | 4.9 | 339 | 581 | 555 | 326 |
| `swamp` | Swamp Blaster | Bravado | 4 | 94 |  |  |  |  |  |

## Compact

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `akane` | Akane | Declasse | 4 | 166 | 8.3 | 434 | 505 | 488 | 351 |
| `blista2` | '85 Blista | Dinka | 2 | 172 | 8.6 | 456 | 476 | 506 | 384 |
| `feroci` | '98 Feroci | Karin | 4 | 183 | 6.7 | 509 | 548 | 541 | 409 |
| `raiden` | Raiden | Coil | 4 | 222 | 3.8 | 678 | 771 | 597 | 472 |

## Motorcycle

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `alvinov1` | Alvino V1 | Principe | 2 | 217 | 3.7 | 695 | 790 | 806 | 793 |
| `avarus` | Avarus | LCC | 2 |  |  | 369 | 464 | 537 | 486 |
| `carbonrs` | Carbon RS | Nagasaki | 2 | 210 | 4.0 | 670 | 779 | 806 | 764 |
| `cliffhanger` | '72 Cliffhanger | Western | 2 | 167 | 6.2 | 498 | 588 | 691 | 546 |
| `double` | Double-T | Dinka | 2 | 204 | 3.8 | 635 | 797 | 787 | 748 |
| `eboost` | FAN-E | Shift-E | 1 | 48 |  |  |  |  |  |
| `enduro` | '72 Enduro | Dinka | 2 | 152 | 6.7 | 395 | 579 | 694 | 520 |
| `esskey` | Esskey | Principe | 2 | 190 | 5.8 | 571 | 684 | 707 | 654 |
| `fcr` | FCR 1000 | Übermacht | 1 | 196 | 4.5 | 597 | 747 | 671 | 659 |
| `lectro` | Lectro | Principe | 2 | 205 | 4.7 | 647 | 742 | 820 | 752 |
| `manchez` | Manchez | Maibatsu | 2 | 153 | 6.7 | 395 | 584 | 695 | 520 |
| `nightblade2` | Nightblade | Western | 2 | 159 | 6.1 | 443 | 598 | 537 | 588 |
| `nimbe` | Nimbe | Nagasaki | 2 | 119 | 15.2 | 269 | 350 | 476 | 361 |
| `pulsebike` | Pulsebike | Western | 1 | 258 | 4.1 | 872 | 749 | 784 | 777 |
| `ragno` | Ragno | Taci | 2 | 119 | 14.4 | 268 | 363 | 529 | 361 |
| `sanchez` | Sanchez | Maibatsu | 2 | 147 | 7.1 | 395 | 594 | 687 | 520 |
| `sfb1000` | SFB 1000 | Nagasaki | 2 | 223 | 3.4 | 715 | 818 | 864 | 817 |
| `sovereign107` | Sovereign 107 | Western | 2 | 185 | 5.6 | 500 | 582 | 669 | 589 |
| `zombieb` | Zombie Bobber | Western | 2 | 161 | 7.5 | 450 | 536 | 572 | 559 |

## Bicycle

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `aphid` | Aphid | Bravado | 1 | 103 | 13.0 | 215 | 362 | 522 | 298 |
| `bmx` | BMX | Tuff | 1 |  |  |  |  |  |  |
| `cruiser` | Cruiser | Walter | 1 |  |  |  |  |  |  |
| `crusher` | Crusher | Walter | 1 |  |  |  |  |  |  |
| `erode` | Erode | Del Perro | 1 |  |  |  |  |  |  |
| `lombike` | Lombike | Walter | 1 |  |  |  |  |  |  |
| `scorcher` | Scorcher | Del Perro | 1 |  |  |  |  |  |  |
| `tribike` | Aerobike | Endurex | 1 |  |  |  |  |  |  |

## Boat

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `airgator` | Airboat 09 | Airgator | 3 | 100 | 9.7 |  |  |  |  |
| `azure` | Azure | Seashark | 2 | 93 |  |  |  |  |  |
| `blade500` | 500 | Blade | 5 | 198 | 2.8 |  |  |  |  |
| `bombora` | S23 CCS | Bombora | 2 | 67 |  |  |  |  |  |
| `calder` | CB69 | Calder | 1 | 40 |  |  |  |  |  |
| `clarion` | Clarion | Clarion | 5 | 149 | 4.2 |  |  |  |  |
| `coastguard` | Garda | Dingus | 4 | 94 |  |  |  |  |  |
| `cretacean` | Cretacean | Rugger | 1 | 25 |  |  |  |  |  |
| `dibnah` | Dibnah | Calder | 2 | 51 |  |  |  |  |  |
| `dinghy` | Como | Dingus | 4 | 83 |  |  |  |  |  |
| `flatdeck` | Flatdeck | Hulls | 1 | 29 |  |  |  |  |  |
| `fortune` | Fortune | Rugger | 1 | 38 |  |  |  |  |  |
| `hemming` | Hemming | Rugger | 1 | 49 |  |  |  |  |  |
| `inflatableflamingo` | Inflatable Flamingo |  | 1 |  |  |  |  |  |  |
| `inflatabletowring` | Inflatable Tow Ring |  | 1 |  |  |  |  |  |  |
| `kayak` | Kayak | Crest | 1 | 40 |  |  |  |  |  |
| `lurepredator` | L35P | Lure Predator | 3 | 92 |  |  |  |  |  |
| `marquis` | Marquis | Calder | 4 | 20 |  |  |  |  |  |
| `nepa` | Nepa | Dingus | 3 | 104 | 4.3 |  |  |  |  |
| `pontoon` | Pontoon | Hulls | 1 | 19 |  |  |  |  |  |
| `rhode` | Rhode | Rugger | 1 | 97 | 8.0 |  |  |  |  |
| `seacab` | Seacab | Hulls | 1 | 31 |  |  |  |  |  |
| `seaenchantress` | Sea Enchantress | Hulls | 2 | 48 |  |  |  |  |  |
| `seashark` | Hydroblast | Seashark | 2 | 95 |  |  |  |  |  |
| `sedna` | Sedna | Seashark | 2 | 100 | 6.3 |  |  |  |  |
| `shasa` | Shasa | Calder | 2 | 56 |  |  |  |  |  |
| `skivvy` | L20S | Lure Predator | 2 | 64 |  |  |  |  |  |
| `speeder700gt` | 700 GT | Speeder | 4 | 147 | 4.3 |  |  |  |  |
| `squalo` | Squalo | Shitzu | 3 | 69 |  |  |  |  |  |
| `tao` | Tao | Nagasaki | 2 | 71 |  |  |  |  |  |
| `torlan` | Torlan | Calder | 1 | 65 |  |  |  |  |  |
| `yakuruna` | Yakuruna | Calder | 1 | 57 |  |  |  |  |  |

## Plane

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `216cstreamer` | Streamer 216-C | Lapwing | 8 | 77 |  |  |  |  |  |
| `dodo` | Dodo | Mammoth | 4 | 44 |  |  |  |  |  |
| `duster` | Duster | Bottcher | 2 | 67 |  |  |  |  |  |
| `duster2` | 300-H | Lapwing | 1 | 61 |  |  |  |  |  |
| `jet` | 020 | Bottcher | 2 | 183 | 7.7 |  |  |  |  |
| `jet2` | 015A | Bottcher | 2 | 213 | 9.0 |  |  |  |  |
| `mallard` | Mallard | Lapwing | 1 | 232 |  |  |  |  |  |
| `mammatus` | Mammatus | Lapwing | 2 | 61 |  |  |  |  |  |
| `nimbus` | Nimbus | Lapwing | 2 | 205 | 7.1 |  |  |  |  |
| `shamal` | Shamal | Buckingham | 2 | 96 |  |  |  |  |  |

## Helicopter

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `buzzard` | Buzzard | Bottcher | 4 | 241 | 7.2 |  |  |  |  |
| `cargobob` | Cargobob | Hauners | 2 | 165 | 11.6 |  |  |  |  |
| `crake` | Crake | Decker | 4 | 198 | 6.0 |  |  |  |  |
| `dzy200` | DZY 200 |  |  | 90 |  |  |  |  |  |
| `dzy80` | DZY 80 |  |  | 39 |  |  |  |  |  |
| `maverick` | Maverick | Buckingham | 4 | 184 | 7.7 |  |  |  |  |
| `polmav` | Police Maverick | Buckingham | 6 | 204 | 5.3 |  |  |  |  |
| `seasparrow` | Sea Sparrow | Nagasaki | 2 | 7 |  |  |  |  |  |
| `supervolito` | SuperVolito | Buckingham | 4 | 184 | 5.9 |  |  |  |  |
| `swift` | Swift | Buckingham | 4 | 188 | 8.0 |  |  |  |  |
| `valkyrie` | Valkyrie | Buckingham | 8 | 244 | 5.0 |  |  |  |  |
| `volatus` | Volatus | Buckingham | 6 | 173 | 7.7 |  |  |  |  |

## Van

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `boxville` | Boxville | Brute | 6 | 124 | 14.9 | 270 | 275 | 462 | 277 |
| `burrito` | '98 Burrito | Declasse | 4 | 145 | 11.7 | 346 | 382 | 500 | 343 |
| `journey` | '78 Journey | Osprey | 6 | 99 | 20.9 | 248 | 185 | 475 | 255 |
| `minivan` | Sojourn | Bravado | 4 | 171 | 9.3 | 453 | 486 | 556 | 392 |
| `moocher` | '83 Moocher | Willard | 2 | 119 | 25.3 | 254 | 149 | 466 | 280 |
| `rumpo` | Rumpo | Vapid | 4 | 126 | 12.1 | 329 | 374 | 522 | 319 |
| `shifter` | Shifter | Vapid | 6 | 151 | 10.0 | 368 | 425 | 506 | 365 |
| `shuttle` | Shuttle | Vapid | 6 | 132 | 13.6 | 295 | 316 | 599 | 364 |
| `speedo` | Speedo | Vapid | 4 | 146 | 11.6 | 348 | 366 | 496 | 313 |
| `spritz` | Spritz | Benefactor | 2 | 111 | 21.8 | 233 | 228 | 539 | 282 |
| `taco` | Taco Van | Brute | 2 | 127 | 16.6 | 282 | 245 | 465 | 273 |
| `vivanite` | Vivanite | Karin | 4 | 172 | 9.3 | 455 | 427 | 585 | 402 |
| `youga2` | '74 Youga | Bravado | 2 | 133 | 16.3 | 302 | 261 | 479 | 327 |
| `yougaxl` | '79 Youga XL | Bravado | 4 | 126 | 14.1 | 322 | 314 | 501 | 324 |

## Commercial

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `benson` | '97 Benson | Interstate | 2 | 111 | 28.3 | 244 | 178 | 454 | 267 |
| `biff` | Biff | Cartright | 2 | 98 | 34.5 | 221 | 171 | 376 | 275 |
| `brigade` | Brigade | Hauners | 8 | 88 |  |  |  |  |  |
| `hauler` | Hauler | Cartright | 2 | 105 | 35.4 | 211 | 146 | 360 | 237 |
| `iota` | Iota | Maibatsu | 2 | 111 | 23.4 | 267 | 230 | 476 | 262 |
| `mb210` | MB2-10 | JoBuilt | 2 | 102 | 34.7 | 187 | 144 | 536 | 225 |
| `mule` | Mule | Maibatsu | 2 | 121 | 24.8 | 270 | 197 | 464 | 251 |
| `packer` | Packer | MTL | 2 | 107 | 25.6 | 262 | 179 | 369 | 220 |
| `phantom3` | '81 Phantom Custom | JoBuilt | 2 | 102 | 37.0 | 203 | 151 | 430 | 222 |
| `stockade` | '99 Stockade | Interstate | 4 | 120 | 25.4 | 240 | 145 | 468 | 292 |
| `wastelander` | Wastelander | HVY | 2 | 138 | 10.3 | 319 | 386 | 473 | 268 |

## Industrial

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `bison1800` | Bison 1800 | Bravado | 4 | 161 | 8.0 | 407 | 480 | 562 | 325 |
| `blast` | Blast | Mer-Can | 2 | 103 | 12.5 | 205 | 349 | 541 | 251 |
| `bulldozer` | Bulldozer | HVY | 1 | 27 |  |  |  |  |  |
| `crane` | CR5013 | MTL | 1 | 12 |  |  |  |  |  |
| `digger` | B3000 Excavator | Brute | 1 | 23 |  |  |  |  |  |
| `dump` | Dump | MTL | 1 | 43 |  |  |  |  |  |
| `muckspreader` | Mucker | Jack Sheepe |  |  |  |  |  |  |  |
| `rubble` | Rubble | JoBuilt | 2 | 117 | 22.2 | 242 | 209 | 506 | 292 |
| `tiptruck` | D7700 | Declasse | 2 | 130 | 15.6 | 292 | 267 | 491 | 275 |
| `verus` | Verus | Dinka | 1 | 126 | 9.7 | 280 | 467 | 624 | 338 |

## Utility and trailers

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `airtug` | Airtug | HVY | 2 | 36 |  |  |  |  |  |
| `baletrailer` | Bale Trailer |  |  |  |  |  |  |  |  |
| `caddy` | Caddy | Maibatsu | 2 | 63 |  |  |  |  |  |
| `caddy2` | '82 Caddy | Maibatsu | 2 | 63 |  |  |  |  |  |
| `forklift` | Lifta | HVY | 1 | 18 |  |  |  |  |  |
| `freighttrailer` | Freight Trailer |  |  |  |  |  |  |  |  |
| `furrowtc2350` | Furrow TC 2350 | Stanley | 1 | 47 |  |  |  |  |  |
| `graintrailer` | Grain Trailer |  |  |  |  |  |  |  |  |
| `mobilityscooter` | Boomazoom | Maibatsu | 1 | 16 |  |  |  |  |  |
| `quadtrailer` | Quad Trailer |  |  |  |  |  |  |  |  |
| `ripley` | Ripley | Brute | 2 | 37 |  |  |  |  |  |
| `sprayer` | Sprayer | Jack Sheepe |  |  |  |  |  |  |  |
| `spreader` | Spreader | Jack Sheepe |  |  |  |  |  |  |  |
| `telehandler` | TH42 Telehandler | HVY | 1 | 41 |  |  |  |  |  |
| `towtruck` | '80 Yankee | Interstate | 2 | 123 | 20.8 | 260 | 197 | 532 | 312 |
| `tractor2` | '99 Fieldmaster | Jack Sheepe | 1 | 40 |  |  |  |  |  |
| `traileradvert` | Advert Trailer |  |  |  |  |  |  |  |  |
| `trailerbaggage1` | Baggage trailer | HVY |  |  |  |  |  |  |  |
| `trailerbaggage2` | Baggage trailer 2 | HVY |  |  |  |  |  |  |  |
| `trailerboats1` | Boat Trailer |  |  |  |  |  |  |  |  |
| `trailerboats2` | Boat Trailer |  |  |  |  |  |  |  |  |
| `trailerboats3` | Boat Trailer |  |  |  |  |  |  |  |  |
| `trailerboats4` | Boat Trailer |  |  |  |  |  |  |  |  |
| `trailerboats5` | Boat Trailer |  |  |  |  |  |  |  |  |
| `trailerbox` | Box trailer |  |  |  |  |  |  |  |  |
| `trailercar` | Car trailer |  |  |  |  |  |  |  |  |
| `trailerfood` | Food trailer |  |  |  |  |  |  |  |  |
| `trailerfuel` | Fuel trailer |  |  |  |  |  |  |  |  |
| `trailergenerator` | Generator trailer |  |  |  |  |  |  |  |  |
| `trailergooseneck` | Gooseneck trailer |  |  |  |  |  |  |  |  |
| `trailerjetfuel` | Jet fuel trailer |  |  |  |  |  |  |  |  |
| `trailerlivestock` | Livestock trailer |  |  |  |  |  |  |  |  |
| `trailermotorbike` | Motorbike trailer |  |  |  |  |  |  |  |  |
| `trailers` | Trailer |  |  |  |  |  |  |  |  |
| `trailersmall` | Small trailer |  |  |  |  |  |  |  |  |
| `trailersmoker` | Smoker trailer |  |  |  |  |  |  |  |  |
| `trailertip` | Trailer |  |  |  |  |  |  |  |  |
| `traileruld1` | Trailer |  |  |  |  |  |  |  |  |
| `traileruld2` | Trailer |  |  |  |  |  |  |  |  |
| `trailerwyman` | Wyman Trailer |  |  |  |  |  |  |  |  |
| `voyager` | Voyager |  |  |  |  |  |  |  |  |
| `wheelchair` | Wheelchair | Obey | 1 | 13 |  |  |  |  |  |

## Service

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `airbus` | Airport Bus | Whiffler | 1 | 95 |  | 215 | 143 | 414 | 215 |
| `bus2` | Bus | Whiffler | 1 | 104 | 31.2 | 212 | 150 | 402 | 217 |
| `bus2_dmg` | Bus, damaged | Whiffler | 1 | 103 | 34.9 | 225 | 165 | 402 | 217 |
| `bus2_frag` | Bus | Whiffler | 1 | 110 | 37.7 | 226 | 124 | 411 | 200 |
| `coach` | Dashound | Whiffler | 3 | 96 |  | 208 | 132 | 389 | 215 |
| `rentalbus` | Rental Bus | Declasse | 1 | 115 | 16.0 | 277 | 240 | 498 | 283 |
| `trotter` | '95 Trotter | Willard | 2 | 115 | 25.3 | 241 | 169 | 408 | 283 |

## Emergency

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `ambulance` | Ambulance | Declasse | 4 | 121 | 14.9 | 309 | 267 | 510 | 292 |
| `ambulance2` | Ambulance | Interstate | 4 | 128 | 17.2 | 281 | 236 | 528 | 309 |
| `firetruk2` | Pumper | MTL | 5 | 104 | 22.8 | 251 | 185 | 419 | 214 |
| `riot` | Police Riot | Brute | 8 | 121 | 22.0 | 243 | 202 | 465 | 287 |

## Military

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `apc` | APC | Hauners | 2 | 82 |  |  |  |  |  |
| `lazer` | P-996 LAZER | Hauners | 1 | 417 | 1.8 |  |  |  |  |
| `rhino` | Rhino Tank | Hauners | 1 | 53 |  |  |  |  |  |
| `ridgway` | Ridgway | Hauners | 2 | 66 |  |  |  |  |  |

## Train

| Name | Vehicle | Make | Seats | Top speed | Sprint | Speed | Acceleration | Brakes | Handling |
|---|---|---|---|---|---|---|---|---|---|
| `airmule` | Airmule |  |  |  |  |  |  |  |  |
| `freight` | Freight Train |  | 2 |  |  |  |  |  |  |
| `freightcar` | Freight Car |  |  |  |  |  |  |  |  |
| `freightgrain` | Freight Container |  |  |  |  |  |  |  |  |
| `metromule` | Metromule |  |  |  |  |  |  |  |  |
| `metrotrain2` | Metrotrain |  | 1 |  |  |  |  |  |  |
| `tankercar` | TR5000 | XTRX |  |  |  |  |  |  |  |
| `train` | AML 205 | AmLoco | 2 |  |  |  |  |  |  |
| `traincar2` | AML C2 | AmLoco |  |  |  |  |  |  |  |
