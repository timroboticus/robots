# Rooms: what a furnished, lived-in home looks like

Specification for the room generator. The humanoid cleans these rooms: it tidies things away, wipes and
vacuums dirt, and opens and closes doors and drawers. Everything here is numeric so that the generator
and an automatic check can use it.

- Units: metres, kilograms, newtons, seconds, unless a column says otherwise.
- Sizes are W × D × H: width along the wall, depth out from the wall, height.
- `est.` marks my own estimate. Everything else has a source in the Sources column; the numbered
  sources are listed at the end.
- Ranges are uniform unless a typical value is given; then draw from a triangle (min, typical, max).
- Two data files sit beside this one: [`mess.csv`](mess.csv) (what lies where, and where it belongs)
  and [`assets.csv`](assets.csv) (objects we lack, and which can be downloaded).

Contents: 1 Room types · 2 Furniture · 3 Groupings · 4 Clearances · 5 Mess · 6 Dirt ·
7 Articulated furniture · 8 Missing objects · 9 Rules · Open questions · Sources

## What exists today

`modules/objects` makes one square room, 4 to 6 m a side, with furniture along the walls, perhaps a
dining table with chairs, and 5 to 12 small things on the floor. It has no doors, windows, rugs,
storage furniture or kitchens. It has 80 objects in 36 classes. The rooms below are mostly smaller than
4 × 4 m (a hall is often 1.4 m wide), have doors and windows, and need storage that opens.

## 1. Room types

### 1.1 Floor size and shape

| Room | Area m² | Short side | Long side | Shape (probability) | Source |
| --- | --- | --- | --- | --- | --- |
| Living room | 16–30, typ. 22 | 3.4–5.0 | 4.0–6.5 | rectangle 0.70, L 0.30 (open to kitchen or hall) | est., Swedish flats [8][9] |
| Kitchen (closed) | 6–14, typ. 9 | 2.2–3.4 | 2.8–4.5 | rectangle 0.85, L 0.15 | est. [8] |
| Bedroom (main) | 10–16, typ. 12 | 2.7–3.6 | 3.2–4.5 | rectangle 0.95, L 0.05 | est.; 2.7 fits a 2.0 m bed across plus 0.7 m [1] |
| Child's room | 7–12, typ. 9 | 2.4–3.2 | 2.8–4.0 | rectangle 0.95 | est. |
| Hall / entry | 3–8, typ. 5 | 1.2–2.4 | 1.8–4.0 | rectangle 0.60, L 0.40 (corridor turns) | est. |
| Home office | 6–12, typ. 8 | 2.2–3.2 | 2.6–4.0 | rectangle 0.95 | est. |

- L shape: a rectangle with one corner rectangle removed. The removed part is 0.25–0.45 of each side
  (est.). Both arms must be at least as wide as the room type's short side minimum.
- Aspect ratio long/short: 1.0–1.6 for all rooms except the hall (1.0–3.0) and kitchen (1.0–2.0) (est.).
- Walls are 0.10–0.15 m thick inside, 0.25–0.45 m outside (est.). Only the inner face matters for
  the generator.

### 1.2 Ceiling height

| Case | Height | Probability | Source |
| --- | --- | --- | --- |
| Swedish new build | 2.40–2.50, typ. 2.50 | 0.6 | BBR 3:3111 minimum 2.40 m [7] |
| Older European flat | 2.60–3.20 | 0.3 | est. |
| US | 2.44 (8 ft) or 2.74 (9 ft) | 0.1 | est. |

### 1.3 Doors

| Door | Leaf width | Clear opening | Leaf height | Swing | Source |
| --- | --- | --- | --- | --- | --- |
| Interior | 0.70 / 0.80 / 0.90 (wall opening 0.8 / 0.9 / 1.0, Swedish modules 8M–10M) | ≥ 0.80 m in accessible homes | 2.00–2.10 | into the room, away from the hall | BBR 3:143 [6], ISO 21542 [4], ADA ≥ 0.815 m (32") [3] |
| Front (entry) | 0.90–1.00 | ≥ 0.80–0.85 | 2.00–2.10 | Nordic: outward. UK/US: inward (into the hall) | est., common practice |
| Wardrobe / cupboard in hall | 0.40–0.60 per leaf | – | 2.00–2.36 | out | est. |

Placement rules (est. unless noted):

- Hinge side is 0.10–0.30 m from the nearest corner (typ. 0.15). The leaf opens toward that corner, so an
  open door lies flat against the wall.
- Doors per room: living 1–2 (0.3 chance one is a doorless opening 0.9–1.4 m wide), kitchen 1 (0.3
  doorless), bedroom 1, child's room 1, office 1, hall 1 front door + 2–4 interior doors + 0–1
  cupboard.
- Handle: lever, centre 0.95–1.05 m above the floor (ADA allows 0.865–1.22 m [3]), 0.06–0.07 m in from
  the latch edge (est.).
- Threshold: none inside (0–5 mm); front door 10–20 mm (est.). Accessible thresholds ≤ 13 mm (ADA 404.2.5 [3]).
- Door swing: the quarter circle of radius = leaf width on the swing side. See rules D1–D4.

### 1.4 Windows and radiators

| Room | Windows | Width | Sill height | Head height | Source |
| --- | --- | --- | --- | --- | --- |
| Living | 1–3 | 0.9–2.0 | 0.60–0.90 | 2.00–2.20 | est. |
| Kitchen | 1 | 0.9–1.4 | 1.00–1.10 (above a 0.90 counter) | 2.00–2.20 | est. |
| Bedroom | 1–2 | 0.9–1.6 | 0.70–0.90 | 2.00–2.20 | est. |
| Child's room | 1 | 0.9–1.4 | 0.80–0.90 | 2.00–2.20 | est. |
| Office | 1 | 0.9–1.6 | 0.70–0.90 | 2.00–2.20 | est. |
| Hall | 0 (0.2 chance of 1) | 0.6–0.9 | 0.90–1.20 | 2.00–2.20 | est. |

- Glass area ≥ 10 % of floor area in living rooms and bedrooms (Swedish rule of thumb from BBR's older
  advice; est.).
- Windows are on outside walls. A room has 1–2 outside walls (est.). Never on a wall with the room's door
  closer than 0.3 m to the door frame (est.).
- A radiator sits under each window in a Nordic home (0.8 probability, est.): width 0.6 × window width
  to the full window width, 0.08–0.12 deep, 0.30–0.60 high, bottom 0.10–0.15 above the floor. It is a
  fixed obstacle and a dust trap.
- Furniture may stand in front of a window only if it is lower than sill − 0.05 m (desk, bed, sofa,
  low shelf). Wardrobes and tall bookcases never cover a window.

## 2. Furniture per room type

`p` is the probability that the piece is there. `n` is how many. "Req." means p = 1. Place: `wall` = back
to a wall, `free` = in the room, `corner` = in a corner, `on` = on top of another piece.
Doors and drawers are described in section 7.

### 2.1 Living room

| Piece | p | n | W × D × H | Place | COCO class | Source |
| --- | --- | --- | --- | --- | --- | --- |
| Sofa, 3 seats | 0.65 | 1 | 2.00–2.30 × 0.85–0.95 × 0.80–0.90, seat 0.42–0.46 | wall or free (facing TV) | couch | [2], IKEA catalogue sizes (est.) |
| Sofa, 2 seats (if no 3 seats) | 0.35 | 1 | 1.50–1.80 × 0.85–0.90 × 0.80–0.90 | wall | couch | [2] |
| Corner sofa (replaces sofa) | 0.15 | 1 | 2.4–2.9 × 1.6–2.0 (L) × 0.85 | corner | couch | est. |
| Armchair | 0.6 | 1–2 | 0.75–0.90 × 0.80–0.90 × 0.80–1.00 | free, near coffee table | chair | [2] |
| Coffee table | 0.85 | 1 | 0.90–1.30 × 0.50–0.75 × 0.35–0.48; round ⌀ 0.70–1.20 | in front of sofa | dining table | [2], [11] |
| TV | 0.85 | 1 | diag 43–65", typ. 55" (1.40 m): W = 0.872·diag, H = 0.49·diag, D 0.05–0.08 | on TV bench | tv | [10] |
| TV bench (drawers or flap doors) | 0.8 | 1 | 1.20–1.80 × 0.40–0.50 × 0.40–0.60 | wall, facing sofa | – | est. |
| Bookcase | 0.7 | 1–3 | 0.40 or 0.80 × 0.28–0.35 × 1.05–2.02 | wall | – | IKEA Billy sizes (est.) |
| Low shelf / sideboard | 0.4 | 1 | 1.20–1.80 × 0.40–0.47 × 0.70–0.85 | wall | – | est. |
| Side table | 0.5 | 1–2 | 0.40–0.55 × 0.40–0.55 × 0.45–0.60 | at sofa arm | dining table | est. |
| Floor lamp | 0.6 | 1–2 | ⌀ 0.25–0.40 base × 1.50–1.80 | corner, by sofa or armchair | – | est. |
| Rug | 0.7 | 1 | 1.6 × 2.3, 2.0 × 3.0 or 2.4 × 3.0; 0.005–0.015 thick | under coffee table | – | [11] |
| Potted plant | 0.6 | 1–3 | ⌀ 0.3–0.7 × 0.3–1.4 | corner, by window | potted plant | est. |
| Dining table (if L or large room) | 0.3 | 1 | see kitchen | free | dining table | |
| Toy basket (if a child lives there) | 0.3 | 1 | 0.40 × 0.40 × 0.35 | wall | – | est. |

### 2.2 Kitchen

| Piece | p | n | W × D × H | Place | COCO class | Source |
| --- | --- | --- | --- | --- | --- | --- |
| Counter run (base cabinets + worktop) | req. | 1 | modules 0.30/0.40/0.60/0.80 wide; worktop depth 0.60–0.64, height 0.90 (EU 0.85–0.92); toe kick 0.10–0.15 high, 0.05–0.07 deep | wall: one wall (0.35), L (0.40), two rows (0.15), U (0.10) | – | SS 91 42 21 counter 0.90 [9], est. |
| Run length (total counter incl. appliances) | req. | 1 | 2.4–6.0, typ. 3.6 | | | est.; NKBA ≥ 4 m frontage in a large kitchen [5] |
| Sink (in a 0.60 or 0.80 base) | req. | 1 | bowl 0.34–0.50 × 0.35–0.42 × 0.16–0.20 deep | under or near window (0.5) | sink | est. |
| Hob + oven (or freestanding cooker) | req. | 1 | 0.60 × 0.60 × 0.90 | in the run, ≥ 0.30 from a side wall or tall unit | oven | [5] |
| Fridge-freezer | req. | 1 | 0.60 × 0.60–0.68 × 1.75–2.00 | end of run | refrigerator | est. |
| Dishwasher | 0.75 | 1 | 0.60 × 0.58 × 0.82, door drops down | next to sink (≤ 0.9 m) | – | [5] |
| Wall cabinets | 0.9 | 2–6 | 0.40–0.80 × 0.32–0.37 × 0.60–0.90; bottom at 1.40–1.50 | above base run | – | est. |
| Tall cabinet (pantry) | 0.4 | 1 | 0.60 × 0.60 × 2.00–2.20 | end of run | – | est. |
| Kitchen table | 0.7 | 1 | 0.75–0.90 × 0.75–0.90 (2 seats) to 1.20–1.60 × 0.80–0.90 (4 seats) × 0.72–0.76 | free or one side to wall | dining table | [2] |
| Chairs | with table | 2–4 | 0.40–0.50 × 0.45–0.55 × 0.80–0.95 | at table | chair | [2] |
| Waste bin (under sink or free) | 0.6 free | 1 | 0.30 × 0.30 × 0.45 | by counter end | – | est. |
| Microwave, toaster, kettle, coffee maker | 0.6 each | 1 | real sizes, assets.csv | on counter, back 0.05 from wall | microwave, toaster | est. |

### 2.3 Bedroom

| Piece | p | n | W × D × H | Place | COCO class | Source |
| --- | --- | --- | --- | --- | --- | --- |
| Double bed | 0.85 | 1 | mattress 1.40 / 1.60 / 1.80 × 2.00; frame +0.05–0.10 each way; mattress top 0.45–0.60 | head to wall, not under a window if avoidable | bed | [1], est. |
| Single bed (if no double) | 0.15 | 1 | 0.90 × 2.00 | long side or head to wall | bed | [1] |
| Nightstand | 0.85 | 2 with double, 1 with single | 0.40–0.50 × 0.35–0.45 × 0.45–0.60, 1–2 drawers | beside bed head | – | est. |
| Wardrobe (hinged doors 0.75, sliding 0.25) | 0.85 | 1–2 | 1.00–2.00 wide in 0.50 modules × 0.58–0.60 × 2.00–2.36 | wall | – | IKEA PAX sizes (est.), [9] |
| Chest of drawers | 0.6 | 1 | 0.80 × 0.48 × 0.78–1.00, 3–6 drawers | wall | – | IKEA MALM (est.) |
| Laundry basket | 0.7 | 1 | 0.40–0.45 × 0.35 × 0.55–0.60 (≈ 60–80 L) | corner or by wardrobe | – | est. |
| Chair (clothes chair) | 0.4 | 1 | as dining chair | wall | chair | est. |
| Rug (bedside or under bed) | 0.4 | 1 | 0.8 × 1.4 beside, or 1.6 × 2.3 under | | – | est. |
| Mirror (wall or standing) | 0.4 | 1 | 0.4–0.6 × 0.03 × 1.5–1.8 | wall | – | est. |

### 2.4 Child's room (age 3–10)

| Piece | p | n | W × D × H | Place | COCO class | Source |
| --- | --- | --- | --- | --- | --- | --- |
| Bed | req. | 1 | 0.70 × 1.60 (junior, 0.4) or 0.90 × 2.00 (0.6), top 0.30–0.45 | long side to wall | bed | est. |
| Toy box with hinged lid | 0.6 | 1 | 0.60–0.80 × 0.40–0.45 × 0.40–0.50 | wall | – | est. |
| Low shelf with bins (cube shelf) | 0.8 | 1 | 0.77 × 0.39 × 0.77 (2×2) or 1.47 × 0.39 × 0.77 (4×2); cubes 0.33 | wall | – | IKEA KALLAX (est.) |
| Toy bins / baskets in the shelf or on the floor | 0.8 | 2–6 | 0.25–0.38 × 0.25–0.38 × 0.15–0.30 | in shelf cubes or by wall | – | est. |
| Bookshelf (low) | 0.5 | 1 | 0.60–0.80 × 0.25–0.30 × 0.80–1.10 | wall | – | est. |
| Child's table + 2 chairs | 0.5 | 1 | table 0.60–0.80 × 0.50–0.60 × 0.48–0.55; chair seat 0.28–0.33 | free or one side to wall | dining table, chair | est. |
| Desk (age ≥ 6) | 0.4 | 1 | 1.00–1.20 × 0.50–0.60 × 0.60–0.72 | wall, under window | dining table | est. |
| Wardrobe or chest of drawers | 0.8 | 1 | 0.80–1.00 wide × 0.50–0.58 × 1.40–2.00, or chest 0.80 × 0.48 × 0.78 | wall | – | est. |
| Laundry basket | 0.5 | 1 | 0.40 × 0.35 × 0.50 | corner | – | est. |
| Play rug | 0.8 | 1 | 1.2 × 1.8 or 1.33 × 1.33 or ⌀ 1.0–1.5 | centre of free floor | – | est. |

### 2.5 Hall / entry

| Piece | p | n | W × D × H | Place | COCO class | Source |
| --- | --- | --- | --- | --- | --- | --- |
| Doormat | 0.9 | 1 | 0.50–0.60 × 0.80–0.90 × 0.01 | inside the front door, touching its swing edge | – | est. |
| Shoe rack (open shelves, 2–3 levels) | 0.8 | 1–2 | 0.60–0.90 × 0.25–0.35 × 0.40–0.90 | wall, ≤ 1.5 m from front door | – | est. |
| Shoe cabinet (tip-out flaps), instead of rack | 0.2 | 1 | 0.80 × 0.17–0.25 × 1.0–1.3 | wall | – | IKEA STÄLL / HEMNES (est.) |
| Bench (sit to put on shoes) | 0.5 | 1 | 0.80–1.20 × 0.35–0.40 × 0.45 | wall, near door | bench | est. |
| Coat hooks / rail | 0.9 | 4–8 hooks | rail 0.6–1.2 wide, hooks at 1.60–1.80 (kids 1.0–1.2) | wall | – | est. |
| Hall wardrobe | 0.5 | 1 | 0.60–1.20 × 0.40–0.60 × 2.00–2.36 | wall | – | est. |
| Small table / console (keys, mail) | 0.3 | 1 | 0.60–1.00 × 0.25–0.35 × 0.75–0.85 | wall | – | est. |
| Umbrella stand | 0.2 | 1 | ⌀ 0.25 × 0.50 | by door | – | est. |
| Mirror | 0.6 | 1 | 0.4–0.6 × 1.0–1.6 | wall | – | est. |

### 2.6 Home office

| Piece | p | n | W × D × H | Place | COCO class | Source |
| --- | --- | --- | --- | --- | --- | --- |
| Desk | req. | 1 | 1.20–1.60 × 0.60–0.80 × 0.72–0.76 (sit/stand 0.65–1.25) | back to wall, or side to window | dining table | EN 527-1 fixed desk 0.74 [12] |
| Office chair (5-star base) | req. | 1 | base ⌀ 0.60–0.70 × H 0.90–1.20 | at desk | chair | est. |
| Monitor | 0.8 | 1–2 | 24–27": 0.55–0.62 × 0.20 (stand) × 0.40–0.55 | on desk, 0.50–0.75 from front edge | tv | est. |
| Keyboard, mouse, laptop | 0.9 | 1 each | real sizes | on desk | keyboard, mouse, laptop | |
| Desk lamp | 0.7 | 1 | base 0.15–0.20, H 0.40–0.60 | back corner of desk, left for a right-handed user | – | est. |
| Drawer pedestal (on castors) | 0.6 | 1 | 0.42 × 0.58 × 0.60, 3 drawers | under desk or beside it | – | est. |
| Bookcase | 0.8 | 1–2 | 0.80 × 0.28–0.35 × 2.02 | wall | – | est. |
| Filing cabinet / cupboard | 0.3 | 1 | 0.80 × 0.40–0.45 × 0.80–1.20 | wall | – | est. |
| Waste basket | 0.9 | 1 | ⌀ 0.25–0.30 × 0.30 | under or by desk | – | est. |
| Reading chair | 0.3 | 1 | as armchair | corner | chair | est. |

## 3. Groupings and relations

### 3.1 Sofa, TV, coffee table, rug (living room)

| Relation | Value | Source |
| --- | --- | --- |
| TV faces the sofa | angle between TV normal and sofa normal 180° ± 15° | est. |
| Viewing distance D (screen to the viewer's eyes) for a 16:9 screen of diagonal d | D = 0.872·d / (2·tan(θ/2)). θ = 40° gives D = 1.20·d, 30° gives 1.63·d, 20° gives 2.47·d. Draw D in [1.2·d, 2.5·d], prefer [1.2·d, 1.65·d] | SMPTE 30°, THX 40° [10] |
| Eye position | 0.45 m behind the sofa's front edge, 1.05–1.15 m above the floor | est. |
| So: TV front to sofa front edge | D − 0.45. For 55" (1.40 m): 1.23–3.05, preferred 1.23–1.86 | derived |
| TV screen centre height | 0.85–1.15 m (on a 0.40–0.60 bench) | est. |
| Coffee table to sofa front edge | 0.35–0.46 (14–18") | [11] |
| Coffee table length | 0.50–0.70 × sofa width | [11] |
| Coffee table height | sofa seat height −0.08 to +0.02 | est. |
| Coffee table centred on sofa | lateral offset ≤ 0.10 | est. |
| Rug under front legs | the rug reaches ≥ 0.10 m behind the sofa's front legs (≥ 3") but not under the back legs (unless the whole sofa is on it) | [11] |
| Rug width vs sofa | rug long side ≥ sofa width; rug extends ≥ 0.15 beyond the coffee table on all sides | [11] |
| Rug to walls | rug edge 0.20–0.60 from every wall | est. |
| Armchair | 0.3–1.0 from coffee table edge, turned 30–90° toward the sofa; seat-to-seat ≤ 2.4 m | est. |
| Side table | gap 0.02–0.15 from the sofa arm; top within ±0.08 of arm height | est. |
| Floor lamp | within 0.4 m of a sofa end or armchair | est. |
| Bookcases | on a wall that is not between sofa and TV | est. |

### 3.2 Bed group (bedroom, child's room)

| Relation | Value | Source |
| --- | --- | --- |
| Double bed | head against a wall; both long sides free | [1][2] |
| Single bed | head or one long side against a wall | est. |
| Nightstand gap to bed side | 0.00–0.10 | est. |
| Nightstand top | mattress top −0.10 to +0.10 | est. |
| Nightstand back | against the head wall, 0–0.03 | est. |
| Free beside a double bed (each side) | ≥ 0.70 (Neufert), ≥ 0.60 minimum; helper space 0.60 on the far side. The strip starts 0.50 from the head wall: the nightstand stands in the first 0.50 | [1], Boverket/SS 91 42 21 [6][9] |
| Free at the foot | ≥ 0.70; ≥ 0.90 if a wardrobe or chest faces the bed | [1], est. |
| Laundry basket | within 2.0 m of the wardrobe or the door | est. |

### 3.3 Desk group (office, child's room)

| Relation | Value | Source |
| --- | --- | --- |
| Desk back | against a wall (0.7) or side against the window wall (0.3) | est. |
| Chair zone behind the desk front edge | ≥ 0.75 minimum, 0.90–1.10 typical | [1], est. |
| Chair | centred on the knee space, seat front 0.0–0.15 under the desk edge when pushed in; 0.30–0.60 out when used | est. |
| Lamp | back corner, opposite the writing hand (left side for 0.9 of users) | est. |
| Monitor | centred, screen 0.50–0.75 from the desk front edge | est. |
| Pedestal | under desk, one side, front flush with desk edge ± 0.05 | est. |
| Waste basket | within 0.6 of the chair, under or beside the desk | est. |

### 3.4 Dining table and chairs

| Relation | Value | Source |
| --- | --- | --- |
| Width per seat | 0.60 (0.55 min, 0.70 comfortable) | [1] |
| Table depth | ≥ 0.80 for seats on both sides | [1] |
| Seats | 2 (0.75–0.90 square), 4 (1.20–1.60 × 0.80–0.90 or ⌀ 1.00–1.10), 6 (1.80–2.00 × 0.90–1.00) | [1], est. |
| Table edge to wall or furniture, behind seats, nobody passes | ≥ 0.81 (32") | NKBA [5] |
| Same, someone walks behind a seated person | ≥ 0.91 edge-pass (36"), ≥ 1.12 walk-past (44") | NKBA [5] |
| Same, wheelchair passes | ≥ 1.52 (60") | NKBA [5] |
| Side without seats | ≥ 0.60 to a wall, or flush to the wall (0.0) | est. |
| Chair pushed in | seat front 0.0–0.15 under the table edge | est. |
| Chair pulled out (lived-in) | seat front 0.20–0.45 out from the edge, yaw ± 20° | est. |

### 3.5 Kitchen counter run and work triangle

| Relation | Value | Source |
| --- | --- | --- |
| Work triangle: sink, hob, fridge centre-front points | each leg 1.22–2.74 (4–9 ft); sum ≤ 7.92 (26 ft); no leg crosses a tall cabinet or island by more than 0.30 | NKBA [5] |
| One-wall kitchen (no triangle) | order fridge – sink – hob or hob – sink – fridge; sink to hob ≥ 0.60 counter between | est. |
| Work aisle between counter fronts (or counter and table) | ≥ 1.07 (42") one cook; ≥ 1.22 (48") two cooks | NKBA [5] |
| Walkway past the kitchen | ≥ 0.91 (36") | NKBA [5] |
| Free floor in front of the counter (accessible design) | ≥ 1.20 deep; turning circle ⌀ 1.50 somewhere | est. from SS 91 42 21 / ISO 21542 [4][9] |
| Landing beside the sink | ≥ 0.60 one side, ≥ 0.45 the other | NKBA [5] |
| Landing beside the hob | ≥ 0.30 one side, ≥ 0.38 the other | NKBA [5] |
| Landing on the fridge handle side | ≥ 0.38 | NKBA [5] |
| Prep counter | ≥ 0.90 continuous, next to the sink | NKBA [5] |
| Dishwasher | edge ≤ 0.91 from sink edge; 0.53 free to stand beside its open door | NKBA [5] |
| Hob | not under a window; not at the very end of a run (≥ 0.30 counter or wall gap) | NKBA [5], est. |
| Fridge | at an end of the run, door hinge on the side toward the wall | est. |
| Wall cabinets | bottom 0.50–0.60 above the worktop (1.40–1.50 above the floor); not over the hob unless a hood is between | est. |

### 3.6 Storage that opens: wardrobe, chest of drawers, cupboards

| Relation | Value | Source |
| --- | --- | --- |
| Free in front of a hinged wardrobe | ≥ door leaf width + 0.30 (≥ 0.90 for 0.50–0.60 leaves) | [1], est. |
| Free in front of a sliding-door wardrobe | ≥ 0.60 (human), ≥ robot need (rule C5) | est. |
| Free in front of a chest of drawers | ≥ drawer travel + 0.50 (≈ 0.90–1.00) | [1], est. |
| Free in front of kitchen base cabinets | ≥ drawer travel + 0.60 ≈ 1.10–1.20 | est., consistent with NKBA work aisle [5] |
| Hinged door's swing next to a wall | if a hinged door's hinge side is within 0.05 of a side wall, use a 155–170° hinge or leave 0.10 gap so the door opens past 90° | est. |
| Two doors that can hit | the swing areas of a room door and a furniture door must not overlap | est. |

## 4. Clearances

Human values from the sources, then the value the generator should use. The robot is the Berkeley
Humanoid Lite with radius `r` (default 0.20 in `RoomConfig.robot_radius_m`). Where the human value is
larger, use the human value: rooms must look real.

| ID | What | Human value | Source | Generator value |
| --- | --- | --- | --- | --- |
| C1 | Main walkway (door to door, door to each piece) | ≥ 0.91 (36"); ≥ 0.80 tight | NKBA [5], ADA 403.5.1 [3] | ≥ max(0.80, 2r + 0.20) |
| C2 | Secondary path (between furniture, to a window) | ≥ 0.60 | [1] | ≥ max(0.60, 2r + 0.10) |
| C3 | Turning space somewhere in the room | ⌀ 1.50 (ADA ⌀ 1.525) | ISO 21542 [4], ADA 304 [3] | ⌀ ≥ max(1.20, 2r + 0.6) in rooms ≥ 7 m² (est.) |
| C4 | In front of a room door, both sides | 1.50 × 1.50 (accessible); 0.90 × leaf width + 0.30 normal | [4], est. | free rectangle: door width + 0.30 wide, 0.90 deep, both sides; on the swing side add the swing area |
| C5 | In front of a drawer or furniture door | drawer travel + 0.50; leaf width + 0.30 | [1], est. | travel + 2r + 0.10 |
| C6 | Beside a double bed (access side), from 0.50 past the head wall to the foot | ≥ 0.70 (0.60 min) | [1], [6] | ≥ max(0.60, 2r + 0.10) |
| C7 | Foot of a bed | ≥ 0.70 | [1] | ≥ max(0.70, 2r + 0.10) |
| C8 | Behind dining chairs, no traffic | ≥ 0.81 | [5] | ≥ 0.81 |
| C9 | Behind dining chairs, traffic | ≥ 1.12 | [5] | ≥ 1.12 |
| C10 | Kitchen work aisle | ≥ 1.07 | [5] | ≥ 1.07 |
| C11 | Desk chair zone | ≥ 0.90 (0.75 min) | [1] | ≥ 0.90 |
| C12 | Door swing area | stays free of furniture and floor objects | ADA 404.2.4 [3] | quarter circle r = leaf width + 0.05 |
| C13 | Latch side, pull side | ≥ 0.45 (18") beside the latch (0.60 in ISO 21542) | ADA 404.2.4 [3], [4] | ≥ 0.30 free wall beside the latch side of the frame (est.) so the robot can reach the handle |
| C14 | Wall gap for robot cleaning (sofa, beds, cabinets not on legs) | – | – | either 0.0–0.03 (against wall) or ≥ 2r + 0.05 (robot fits); never in between (est.) |
| C15 | Under-furniture gap | sofas, beds on legs: 0.08–0.20 clear under (est.) | est. | record it per piece: vacuum reaches under if gap ≥ vacuum head height |

## 5. Mess: what lies where, and where it belongs

The full table is [`mess.csv`](mess.csv). Columns: room, item, COCO class, where it lies (with shares),
probability present in a messy room, count range in a messy room, how it lies, home (where it belongs
when tidy), how it goes home, asset.

Mess levels (est.):

| Level | Name | Count factor | Furniture state |
| --- | --- | --- | --- |
| 0 | tidy | 0 (nothing out of place) | all doors and drawers closed, chairs pushed in |
| 1 | lived-in | 0.3–0.5 × messy counts, round up | 0–1 door or drawer ajar 5–30°, chairs 50 % pulled out |
| 2 | messy | the counts in mess.csv | 1–3 doors or drawers open (ajar 5–30° or fully), chairs 80 % pulled out |
| 3 | very messy (rare, 0.05) | 1.5 × messy | as messy, plus 1–2 things tipped over |

Totals per room in a messy room (sum of the expected counts, est.):

| Room | Loose things | Main kinds | Biggest home |
| --- | --- | --- | --- |
| Living room | 8–20 | cups, plates, remote, books, cushions, blanket, toys | kitchen sink, bookshelf, sofa |
| Kitchen | 10–25 | dirty dishes, cutlery, pans, food packages | sink / dishwasher, cupboards, fridge |
| Bedroom | 8–25 | clothes on bed, floor and chair; socks; cups; books | laundry basket, wardrobe, drawers |
| Child's room | 15–50 | toys (blocks in clusters), plush toys, books, clothes, crayons | toy box, bins, bookshelf, laundry basket |
| Hall | 6–20 | shoes (pairs split), bags, jackets, mail | shoe rack, hooks, bench |
| Office | 8–30 | papers, cups, books, pens, paper balls | desk stack / drawer, bookshelf, waste basket, kitchen |

How things lie (est.):

- On the floor: 70 % within 0.5 m of a piece of furniture or a wall, 30 % in the open. In a child's room
  60 % are within 1.5 m of the play rug or the toy storage, often in clusters of 3–15 with 0.05–0.40
  spacing.
- On tables and counters: ≥ 0.03 from the edge, 0.1 chance of being 0.0–0.03 from the edge (near falling).
- Upright 80 % for cups, bowls, bottles; tipped 20 %. Books: flat 60 %, open face-down 20 %, standing 20 %.
- Shoes: as split pairs, the second shoe 0.05–0.80 from the first, yaw random; 20 % on their side.
- Clothes: crumpled heaps 0.20–0.45 across, 0.05–0.15 high; or flat over a chair back or bed edge.
- Nothing lies in a door swing area, on stairs, or where it blocks every way to the target (rules M1–M4).

Homes (where things belong). Each home has a capacity; rule M6 checks that all things fit.

| Home | Lives in | Takes | Opening | Capacity (est.) |
| --- | --- | --- | --- | --- |
| Sink / dishwasher | kitchen | dishes, cups, cutlery, pans | open top (sink), drop-down door (dishwasher) | sink 15 items; dishwasher 12 place settings |
| Kitchen cupboard / drawer | kitchen | clean dishes, food packages, cutlery | hinged door, drawer | 0.02–0.05 m³ per shelf |
| Fridge | kitchen | milk, food | hinged door | – |
| "To the kitchen" spot (when the kitchen is not in the scene) | by the room door | dishes, cups | a tray on the floor or a table near the door | 10 items |
| Bookshelf | living, office, child | books, magazines, games | open | 0.8 m of shelf ≈ 25–30 books |
| Toy box | child, living | toys, balls, blocks | hinged lid | 0.15–0.25 m³ |
| Toy bins (in a cube shelf) | child | small toys, blocks, figures | open top | 0.02–0.03 m³ each |
| Bed (head end) | bedroom, child | pillows, plush toys (2–6) | – | – |
| Sofa (back corners, seat) | living | cushions, folded blanket | – | – |
| Laundry basket | bedroom, child | worn clothes, socks, towels | open or lid | 0.06–0.08 m³ |
| Wardrobe / chest of drawers | bedroom, child | clean clothes (folded) | hinged/sliding door, drawers | – |
| Shoe rack | hall | shoes, in pairs, toes to the wall | open | 2–3 pairs per 0.6 m shelf |
| Coat hooks / bench | hall | jackets, bags, hats | – | 1–2 items per hook |
| Waste basket | office, kitchen, living | paper balls, wrappers | open | 0.01–0.02 m³ |
| TV bench top / tray | living | remotes, game controllers | open | – |
| Desk (stack, pen cup) or pedestal drawer | office | papers, pens | open / drawer | – |

## 6. Dirt

The engine's dust today stays in the air (ADR 0020). For cleaning, dirt must lie on surfaces. Below:
where it collects, how much after about one week without cleaning, and what it is made of.

### 6.1 Anchors from measurements

| Measure | Value | Source |
| --- | --- | --- |
| Settled dust indoors, homes in southern Europe | 0.11–3.52, mean 0.675 µg/cm²/day = mean 6.75 mg/m²/day ≈ 0.05 g/m² per week (airborne settling only) | [13] |
| Indoor dust loading rate, homes in Giza (dusty city) | 0.49–3.77, mean 1.58 g/m² per week | [14] |
| Surface dust on old carpets before vacuuming | 0.32–14.4, median 1.30 g/m² (fine); total 0.7–21.1, median 2.9 g/m² | [15] |
| Deep dust in carpets | 8.3–465, median 63 g/m² | [15] |
| Share of indoor dust from outdoors | 30–40 %; the first ≈ 4 steps inside the door take ≈ 85 % of what is tracked in | [16] (secondary, citing US EPA) |

A Nordic home with hard floors and shoes off at the door lies between the first and second rows. The
values below are estimates in that range.

### 6.2 Where dirt collects (hard floor, about one week)

| Zone | Where exactly | g/m² after 1 week | Main kind | Source |
| --- | --- | --- | --- | --- |
| Open floor | anywhere not listed below | 0.05–0.5, typ. 0.2 | fine dust, lint, hair | est. from [13][14] |
| Entry zone | hall: from the front door 1.2 m inward, door width + 0.4 wide; the doormat holds 50–70 % of it | 3–15, typ. 6 (floor); mat 10–40 | sand and grit, leaves, wet dirt from shoes | est. from [14][16] |
| Room doorways | 0.6 m each side of an interior threshold, door width | 0.5–2 | fine dust, grit | est. |
| Under the dining or kitchen table | the table footprint + 0.4 m all round | 2–10, typ. 4 | crumbs, food bits, some spills | est. |
| Kitchen floor in front of the counter | strip 0.6–0.8 m deep along the run; heaviest in front of hob and sink | 1–5, typ. 2 | crumbs, flour, rice, splashes | est. |
| Kitchen counter top | worktop between the hob, sink and wall | 0.5–3 crumbs + 0–3 dried spills | crumbs, sugar, coffee grounds | est. |
| Along walls and in corners | strip 0.10 m from the wall (skirting), corners 0.25 × 0.25 | 2–3 × open floor | lint, hair, dust bunnies 10–50 mm | est. |
| Under the sofa front edge | strip 0.30 m deep under the front, and 0.30 in front of it | 1–3 | crumbs, lint, small toys | est. |
| Beside the bed | strip 0.5 m on each access side | 0.5–2 | lint, skin flakes, hair | est. |
| Under furniture with a gap | under beds and sofas on legs | 1–3 × open floor | dust bunnies | est. |
| Child's play area | rug and 0.5 m around it | 1–4 | crumbs, paper bits, sand, crayon bits | est. |
| Desk area | 0.8 m round the chair | 0.3–1 | dust, eraser crumbs, hair | est. |
| Tops of furniture (shelves, nightstands, TV bench) | horizontal tops | 0.03–0.2 per week | fine dust only | est. from [13] |
| Rug (carpet) | whole rug | 1–5 surface, more inside (deep dust) | fine dust, grit, crumbs | [15] |

Pets add +50–100 % to every zone, mostly hair (est.). A home where shoes stay on indoors has 2–3 × the
entry and doorway values (est.).

### 6.3 Particle sizes

| Kind | Size | Particle density (g/cm³) | How it behaves | Cleaned by | Source |
| --- | --- | --- | --- | --- | --- |
| Fine dust (mineral, skin, fibre bits, soot) | 1–100 µm; a third or more of floor dust mass is < 150 µm | 1.0–2.5 | sticks to surfaces; rises into the air when disturbed; settles in minutes (> 10 µm) to hours (< 3 µm) | vacuum, damp cloth | est., [17] |
| Lint, hair, fibres | 0.1–20 mm long, 10–100 µm thick | 1.3 | clumps into bunnies along walls and under furniture | vacuum | est. |
| Sand and grit (tracked in) | 0.06–2 mm | 2.65 | rolls, scratches floors, heavy | vacuum, broom | est. (sand definition 0.063–2 mm) |
| Crumbs (bread, biscuits) | 0.5–10 mm | 0.2–0.5 | light, bounce and scatter 0.1–0.5 m when dropped | vacuum, wipe on tables | est. |
| Food bits (rice, cereal, pasta) | 5–30 mm | 0.6–1.5 | single pieces, can be picked | vacuum, pick | est. |
| Dried spills (coffee, juice, milk) | spots 20–300 cm² | – | sticky film; vacuum does not lift it | damp cloth | est. |
| Paper bits, wrappers | 10–100 mm | – | light, slide in a draught | pick, vacuum | est. |

Amount per spot for the simulation (est.): a crumb drop from a plate is 0.1–1 g spread over ⌀ 0.3 m;
a footprint of grit is 0.05–0.3 g per step in the entry zone.

## 7. Articulated furniture

We build these from panels. Hinge side, travel and force per piece. Mass is the moving part.

### 7.1 Doors (hinged)

| Piece | Leaf W × H × T | Mass kg | Hinges | Handle | Opening angle | Force to open | Closes by itself? | Source |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Interior room door | 0.70–0.90 × 2.00–2.10 × 0.040 | hollow core 8–15, solid 20–35 | 3 butt hinges, 0.20 from top and bottom + middle | lever at 0.95–1.05, 0.065 from the edge; lever turns 30–45°, 0.3–1.0 N·m to free the latch | 90–180°, usually stops at a wall or stop at 95–110° | ≤ 22 N at the handle (ADA limit for interior doors); typical 5–15 N once unlatched | No (0.95). Free-swinging; may drift ± 5° if the frame is out of plumb | ADA 404.2.9 [3], est. |
| Front door | 0.90–1.00 × 2.00–2.10 × 0.06–0.07 | 40–70 | 3–4 heavy hinges | lever + lock at 1.00–1.05 | 90–110° | 20–50 N with a closer | Often (0.5) with an overhead closer, EN 1154 size 2–4 | [18], est. |
| Wardrobe door | 0.40–0.60 × 2.00–2.36 × 0.018–0.020 | 6–12 | 3–4 cup hinges (110°); hinge side at the module edge, pairs open from the middle | knob or bar at 1.00–1.10, or a full-height bar | 110° (155° near walls) | 5–15 N (magnet or hinge spring) | Yes in the last 20–30° (sprung cup hinges); soft-close common | [19], est. |
| Kitchen base cabinet door | 0.30–0.60 × 0.70–0.80 × 0.018–0.020 | 2–4 | 2 cup hinges; hinge side toward the nearest wall or tall unit, away from the sink | top edge, handle at 0.75–0.82 | 110° | 3–10 N | Yes in the last 20–30°, soft-close (0.8) | [19], est. |
| Kitchen wall cabinet door | 0.40–0.60 × 0.60–0.90 | 2–4 | 2 cup hinges | bottom edge, handle at 1.45–1.55 | 110° | 3–10 N | Yes, soft-close | [19], est. |
| Sideboard / TV bench door | 0.40–0.60 × 0.30–0.70 | 1.5–4 | 2 cup hinges or a bottom flap hinge (flap) | 0.30–0.70 | 90–110°; flap 90° down with a stay | 3–10 N | Hinged: yes (sprung). Flap: no | est. |
| Fridge door | 0.60 × 1.10–1.80 | 6–12 incl. shelf contents | 2 hinges; hinge on the wall side | vertical bar on the open side, 0.9–1.3 | 110–130° | 20–60 N to break the gasket seal, then 5–10 N | Yes from below 20–30° (cam hinge) | est. |
| Dishwasher door | 0.60 × 0.70 (drops down) | 7–10 | bottom hinge, springs balance it | top edge, 0.78–0.85 | 90° down (flat) | 10–30 N at the handle | Stays where left between about 15° and 90° (springs); closes from < 15° | est. |
| Toy box lid | 0.60–0.80 × 0.40–0.45 × 0.015–0.020 | 2–4 | 2 hinges at the back + lid support | front edge, or none (lift the edge) | 90–100° | lifting 10–20 N at the front edge (≈ 4–8 N·m about the hinge) | Must not fall closed: the support holds it at any angle from about 5 cm open to fully open | ASTM F834 [20], est. |
| Shoe cabinet tip-out flap | 0.80 × 0.35 × 0.20–0.25 deep | 2–4 incl. shoes | bottom pivot | top edge, 0.4–1.2 | 30–40° | 5–10 N | Yes, falls closed by weight | est. |

### 7.2 Drawers

| Piece | Front W × H | Box depth | Travel (extension) | Handle height (front centre) | Mass empty / full kg | Force to open | Closes by itself? | Source |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Kitchen drawer (cutlery, top) | 0.40–0.80 × 0.08–0.14 | 0.50 (runner 500) | full: 0.45–0.50 | 0.78–0.84 | 3 / 8–12 | 5–15 N; 15–25 N to start from the soft-close catch | Yes: soft-close pulls it shut in the last 0.04–0.06 | [19], est. |
| Kitchen deep drawer (pots) | 0.60–0.80 × 0.25–0.40 | 0.50 | full: 0.45–0.50 | 0.20–0.55 | 5 / 15–30 | 10–25 N | Yes, as above | est. |
| Chest of drawers drawer | 0.70–0.80 × 0.15–0.25 | 0.40–0.45 | 0.75 extension: 0.30–0.35; full on better runners | 0.12–0.95 from bottom to top drawer | 2–4 / 5–10 | 10–30 N (wood or roller runners) | No (0.8), soft-close (0.2) | IKEA MALM (est.) |
| Nightstand drawer | 0.35–0.45 × 0.10–0.15 | 0.30–0.35 | 0.25–0.30 | 0.45–0.55 | 1–2 / 2–4 | 5–15 N | No | est. |
| Desk pedestal drawer | 0.35–0.40 × 0.10 (top), 0.30 (file) | 0.50 | 0.40–0.45 | 0.55 (top), 0.20–0.40 | 2 / 5–15 | 5–20 N | No (0.7) | est. |
| TV bench drawer | 0.60–0.80 × 0.15–0.20 | 0.35–0.40 | 0.30–0.35 | 0.15–0.45 | 2 / 4–8 | 5–15 N | Soft-close (0.5) | est. |

Rules of thumb (est.): drawers open straight out, perpendicular to the front. A drawer pulled past its
travel stops hard. Opening force is roughly μ·m·g + catch, with μ ≈ 0.01–0.03 for ball-bearing runners
and 0.2–0.4 for wood on wood. ADA limits any operable part in accessible design to 22 N (5 lbf) [3].
Handles: bar 0.10–0.32 long, 0.025–0.035 out from the front, or a knob ⌀ 0.025–0.035; 0.2 of fronts
have no handle (push-to-open or grip edge).

### 7.3 Sliding

| Piece | Panel W × H | Mass kg | Travel | Force | Closes by itself? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| Sliding wardrobe door | 0.75–1.00 × 2.00–2.36 | 15–30 | panel width (overlaps the next panel) | 10–30 N to start, 5–15 N rolling | No; soft-stop at the ends (0.5) | est. |

## 8. Objects we lack

The full list is [`assets.csv`](assets.csv). It gives, per thing: whether the robot's YOLO detector
knows it (COCO class), whether we build it from panels, and the exact Poly Haven or Google scanned
objects id with its real size. Poly Haven sizes are from its API (`dimensions`, mm, W × D × H). Google
scanned object sizes are the bounding box of `model.obj` at commit `6ff8d27`, which `tools/objects.toml`
already uses.

Summary:

| Thing | COCO | Available | Best asset (real size W × D × H, m) |
| --- | --- | --- | --- |
| Toy box with lid | no | build | 0.70 × 0.42 × 0.45 |
| Toy bins | no | yes | gso `Curver_Storage_Bin_Black_Small` 0.29 × 0.19 × 0.13; gso `Target_Basket_Medium` 0.27 × 0.27 × 0.22; ph `plastic_crate_02` 0.51 × 0.41 × 0.25 |
| Laundry basket | no | build (nothing near 60 L) | 0.43 × 0.35 × 0.58 |
| Shoe rack | no | build | 0.80 × 0.30 × 0.50 |
| Bookshelf | no | yes (static) or build | ph `Shelf_01` 1.00 × 0.26 × 2.08, `wooden_bookshelf_worn` 1.37 × 0.58 × 2.06, `painted_wooden_shelves` 0.51 × 0.37 × 1.13 |
| Cupboard / sideboard / TV bench | no | build (static look-alikes exist) | ph `modern_wooden_cabinet` 2.44 × 0.52 × 0.68 (static) |
| Chest of drawers | no | build | 0.80 × 0.48 × 0.78–1.00 |
| Nightstand | no | yes (static) or build with a drawer | ph `painted_wooden_nightstand` 0.50 × 0.51 × 0.62, `ClassicNightstand_01` 0.57 × 0.42 × 0.70 |
| Wardrobe | no | build | 1.00 × 0.58 × 2.01 |
| Kitchen counter run, sink, fridge | sink, refrigerator | build | see 2.2 |
| Cooker | oven | yes | ph `electric_stove` 0.50 × 0.65 × 0.86 (rigged) |
| Room doors, windows, radiators, doormat, rugs | no | build | see 1.3, 1.4 |
| Shoes | no | yes | gso `ASICS_GEL1140V_WhiteBlackSilver` 0.11 × 0.28 × 0.12 and many more; single shoes, mirror for the pair |
| Toys | some | yes | gso `FIRE_TRUCK` (truck), `Vtech_Cruise_Learn_Car_25_Years` (car), `Schleich_Spinosaurus_Action_Figure`, `STACKING_RING`, `OVAL_XYLOPHONE` … |
| Plates | no | yes | gso `Threshold_Bistro_Ceramic_Dinner_Plate_Ruby_Ring` ⌀ 0.27 × 0.03 |
| Cutlery | fork, knife, spoon | partly | ph `fish_knife` (knife), `wooden_spoon` (spoon); no fork |
| Glass (drinking) | wine glass | no | build or look further |
| Remote control | remote | no | build: 0.045 × 0.17 × 0.02 box with buttons texture |
| Cell phone | cell phone | no | build: 0.075 × 0.15 × 0.008 |
| Clothes (shirts, trousers, socks) | no | no | folded towels exist (gso `Provence_Bath_Towel_Royal_Blue`); crumpled clothes need cloth or rigid "heap" meshes — open question |
| Cushions | no | yes | ph `throw_pillows_01` (a set, 1.02 × 0.63 × 0.45) |
| Single book | book | partly | gso `Eat_to_Live_…_Book` 0.14 × 0.05 × 0.21; or build a textured box |
| Waste basket | no | yes | gso `Hefty_Waste_Basket_Decorative_Bronze_85_liter` 0.27 × 0.20 × 0.30 |
| Dust pan and brush, broom | no | yes | gso `Ocedar_Snap_On_Dust_Pan_And_Brush_1_ct`, ph `dustpan`, `plastic_broom` |

## 9. Rules a generated room must pass

Each rule is a check on the layout. Parameters: `r` robot radius (default 0.20), `reach` (default 0.30),
`travel` a drawer's travel, `leaf` a door leaf width. Distances are on the floor plan between
footprints (the rotated rectangles), unless noted. `free` means no furniture footprint and no floor
object. Severity: **must** (reject the room) or **should** (count violations; reject if more than 2).

### Geometry

| ID | Rule | Severity |
| --- | --- | --- |
| G1 | Floor area, short side, long side and aspect ratio are inside the ranges in 1.1 for the room type. | must |
| G2 | Ceiling height ∈ [2.40, 3.20]. | must |
| G3 | Every footprint lies inside the floor polygon (L shapes included), ≥ 0.00 from walls, and no two footprints overlap (except `on` pieces and rugs, which may lie under furniture). | must |
| G4 | Every piece's height < ceiling − 0.05. Wall cabinets and shelves end ≤ ceiling. | must |
| G5 | Nothing taller than sill − 0.05 stands in front of a window (footprint within 0.60 of the window wall, overlapping the window's span). | must |
| G6 | Radiators are 0.08–0.12 deep, under windows; no furniture closer than 0.05 to a radiator's front. | should |

### Doors and windows

| ID | Rule | Severity |
| --- | --- | --- |
| D1 | Every room has ≥ 1 door. A hall has exactly 1 front door. | must |
| D2 | Every door swings fully: the swing area (quarter circle of radius leaf + 0.05 about the hinge, from closed to the open angle ≥ 90°) is free of furniture, rugs thicker than 0.010 and floor objects. | must |
| D3 | A door's hinge side is 0.10–0.30 from a corner and the open leaf lies against a wall or stop. | should |
| D4 | In front of every door, both sides: free rectangle (door width + 0.30) × 0.90. | must |
| D5 | Beside the latch side of every door: ≥ 0.30 of free wall (no furniture deeper than 0.10). | should |
| D6 | Swing areas of two doors (room doors or furniture doors) do not overlap, unless one is a wardrobe in a hall that opens away from the room door. | must |
| D7 | Every furniture door opens to ≥ 90° (wardrobe, cabinet) or its drawer to full travel without touching walls, other furniture or other open doors. | must |
| D8 | Clear opening of a door ≥ 0.80 and ≥ 2r + 0.15. | must |

### Paths and clearances

| ID | Rule | Severity |
| --- | --- | --- |
| P1 | From each room door, a path of width ≥ max(0.80, 2r + 0.20) reaches the front (operating side) of every piece of furniture and every other door. | must |
| P2 | Every floor object, every home (section 5) and every handle has a point within `reach` that the robot can stand on (`is_free(point, r)`), connected to the room door. | must |
| P3 | In rooms ≥ 7 m², a free circle of diameter ≥ max(1.20, 2r + 0.60) exists. | should |
| P4 | Clearances C5–C11 in section 4 hold for every piece of that kind. | must |
| P5 | Gap between a piece's back and its wall is 0.00–0.03 or ≥ 2r + 0.05 (C14). Gap between two pieces is 0.00–0.03 or ≥ 2r + 0.05. Exempt: pairs in a group (section 3: nightstand–bed, side table–sofa, coffee table–sofa, chair–table, pedestal–desk, waste basket–desk), pieces that do not stand on the floor, and pieces on legs with an under-gap ≥ 0.08. | should |
| P6 | The robot can stand within 0.10 of every dirt zone it must clean, or the zone is under a piece whose under-gap is ≥ the vacuum head height. | must |

### Furniture and groups

| ID | Rule | Severity |
| --- | --- | --- |
| F1 | Required pieces (p = 1 in section 2) are present. | must |
| F2 | Pieces marked `wall` have their back ≤ 0.03 from a wall (≤ 0.10 for sofas). | must |
| F3 | Living room with sofa and TV: they face each other (180° ± 15°); TV-to-eye distance ∈ [1.2·d, 2.5·d]. | must |
| F4 | Coffee table front edge 0.35–0.46 from the sofa's front edge; length 0.50–0.70 × sofa width; centred ± 0.10. | should |
| F5 | A rug under a sofa group reaches ≥ 0.10 behind the sofa's front legs and ≥ 0.15 beyond the coffee table on every side; rug edges 0.20–0.60 from walls. | should |
| F6 | Double bed: head to a wall, ≥ 0.60 free on both long sides (from 0.50 past the head wall), ≥ 0.70 at the foot (≥ 0.90 if a storage front faces the bed). | must |
| F7 | Nightstands touch the head wall, ≤ 0.10 from the bed, top within ± 0.10 of the mattress top. | should |
| F8 | Dining table: chairs are around it with ≥ 0.81 from the table edge to a wall behind each chair (1.12 if the path P1 runs there); 0.55–0.70 of edge per chair. | must |
| F9 | Kitchen: sink, hob and fridge are in the run; triangle legs 1.22–2.74, sum ≤ 7.92 (skip for one-wall runs < 3.0 m); landing areas per 3.5 (for runs < 3.6 m only a should, with minimums sink 0.45 + 0.30, hob 0.30 + 0.30, fridge 0.30; the dishwasher's worktop counts as landing); work aisle ≥ 1.07. | must |
| F10 | Desk: free chair zone ≥ 0.90 deep across the desk's knee space. | must |
| F11 | Every home in section 5 that the room's mess needs is present in the room, or a "to the kitchen" spot is placed by the door. | must |

### Mess and dirt

| ID | Rule | Severity |
| --- | --- | --- |
| M1 | No floor object within 0.60 of a door's frame or in its swing area (D2). | must |
| M2 | No floor object on a path P1 at a place where it leaves < 2r + 0.10 free width, unless the task is to clear that path. | should |
| M3 | Objects on a table, counter or shelf rest fully on it: centre of mass ≥ 0.03 inside the edge (0.10 of them may be 0.0–0.03, "near falling"). | must |
| M4 | Objects do not overlap each other or furniture; they rest (settled after 1 s of physics: speed < 0.01 m/s). | must |
| M5 | Each object's home exists (F11) and is reachable (P2); the object fits the home's opening (largest object side < opening diagonal − 0.02). | must |
| M6 | Capacity: the summed bounding-box volume of things going to a container home ≤ 0.6 × the container's inner volume. | must |
| M7 | Counts per room stay inside the ranges in mess.csv for the chosen mess level; a tidy room (level 0) has every object at its home and every door and drawer closed. | must |
| M8 | Dirt amounts per zone are inside the ranges in 6.2; mean over the floor ≤ 1.5 g/m² in living rooms, bedrooms and offices, ≤ 3 g/m² in kitchens and children's rooms, ≤ 12 g/m² in halls (doormat included) (est.). | should |
| M9 | A thing whose home is in another room (dishes in a bedroom) is ≤ 0.6 of the loose things (a living room's dishes are about half its mess); the "to the kitchen" tray (F11) keeps such tasks inside the room. | should |

### Robot-specific

| ID | Rule | Severity |
| --- | --- | --- |
| R1 | Every home's opening (shelf, box rim, basket rim, drawer when open) has its height within the robot's reach band [0.0, `reach_top`] (default `reach_top` 0.90, est. for the Berkeley Humanoid Lite; confirm). Homes above it are allowed but marked unreachable, and no object is assigned to them. | must |
| R2 | Every handle the robot must use is within the reach band. Wall cabinets (handle 1.45–1.55) and coat hooks (1.60–1.80) are above it: no tasks on them. | must |
| R3 | Doors the robot must open need ≤ the robot's push/pull force at the handle (parameter; check D-force ≤ robot limit). | must |

## Open questions

1. Robot reach: how high can the Berkeley Humanoid Lite place a thing, and how hard can it push and
   pull? I assumed a reach band up to 0.90 m. Many real homes (wall cabinets, coat hooks, upper shelves)
   are above it.
2. Clothes: rigid crumpled meshes, or cloth (MuJoCo flex)? Neither source has shirts, socks or
   trousers. Folded towels from Google scanned objects can stand in for folded laundry.
3. One room or a flat? Dishes belong in the kitchen. If each scene is one room, we use a "to the
   kitchen" tray by the door (rule F11). A small flat (hall + 2–3 rooms) would be more real.
4. Dirt as particles or as a field? The amounts in 6.2 work for both. The physicist should decide.
5. Single shoes: Google scanned objects are one shoe each. Mirroring the mesh gives the other one;
   check the license allows it (CC-BY 4.0 allows changes with credit).
6. Sizes to verify in a viewer before use: Poly Haven `gamepad` (0.40 m wide, too big for one
   controller), `rubber_boots` (0.89 m wide: a pair spread out), and the Google boxes that may be
   packaged products (`Wooden_ABC_123_Blocks_50_pack`, `LEGO_Duplo_Build_and_Play_Box_4629`,
   `Hasbro_Life_Board_Game`).
7. COCO mapping of toys: YOLO may call a toy fire truck a `truck` and a toy car a `car`. Is that wanted,
   or should toys be one class?
8. The current generator's rooms are 4–6 m squares. Halls (1.2–2.4 m) and kitchens need narrower rooms
   and L shapes, and so a non-square floor and walls with openings.

## Sources

1. Neufert, E. and P., *Architects' Data*, 4th ed., Wiley-Blackwell, 2012: bedroom, dining and storage
   clearances (book; values as commonly quoted).
2. Neufert (as 1), furniture sizes; and manufacturer catalogue sizes (IKEA) for typical European
   furniture. Marked est. where I used catalogue memory.
3. US Access Board, *2010 ADA Standards*: 403.5.1 route width 36"; 304 turning space 60"; 404.2.3
   clear width 32"; 404.2.4 maneuvering clearances; 404.2.5 thresholds; 404.2.9 opening force 5 lbf
   interior doors; 309.4 operable parts 5 lbf. https://www.access-board.gov/ada/ ,
   https://www.access-board.gov/ada/guides/chapter-4-entrances-doors-and-gates/
4. ISO 21542:2021 *Building construction — Accessibility and usability of the built environment*
   (door clear width ≥ 800 mm, manoeuvring space 1500 × 1500 mm, latch-side space). Not read in full;
   values as commonly summarized.
5. NKBA *Kitchen Planning Guidelines* (work triangle 4–9 ft legs, ≤ 26 ft; work aisle 42"/48";
   walkway 36"; seating clearance 32"/36"/44"/60"; landing areas). https://kb.nkba.org/uploads/2022/05/Kitchen-Planning-Guidelines.pdf ;
   summary at https://www.thewcsupply.com/pages/kitchen-design-guidelines-standard-clearances
6. Boverket, BBR 3:1 accessibility (door clear passage ≥ 0.80 m) and helper space beside a bed (0.60 m).
   https://www.boverket.se/sv/PBL-kunskapsbanken/regler-om-byggande/boverkets-byggregler/tillganglighet/medhjalpare/
7. Boverket, BBR 3:3111 room height in dwellings ≥ 2.40 m.
    https://www.boverket.se/sv/PBL-kunskapsbanken/regler-om-byggande/boverkets-byggregler/rumshojd/
8. Boverket, dwelling design (bostadsutformning).
    https://www.boverket.se/sv/PBL-kunskapsbanken/regler-om-byggande/boverkets-byggregler/bostadsutformning/
9. SS 91 42 21:2006 *Byggnadsutformning – Bostäder – Inredning – Mått för bostäder* (Swedish
    standard referenced by BBR; furniture, fittings and their use areas). Not read in full.
    https://www.sis.se/en/produkter/construction-materials-and-building/buildings/residential-buildings/ss-914221-d44b2736/
10. Optimum HDTV viewing distance (SMPTE 30°, THX 40°). https://en.wikipedia.org/wiki/Optimum_HDTV_viewing_distance
11. Coffee table 14–18" from the sofa, length about 2/3 of the sofa, rug under front legs.
    https://www.wayfair.com/sca/ideas-and-advice/rooms/coffee-table-size-guide-T1084 ,
    https://www.homesandgardens.com/interior-design/how-much-of-your-couch-should-sit-on-the-rug ,
    https://www.apartmenttherapy.com/living-room-layouts-the-ideal-measurements-for-everything-in-the-room-206734
12. EN 527-1 *Office furniture — Work tables and desks — Dimensions* (fixed height 740 mm).
13. Settled dust in southern European dwellings, *Atmosphere* 2021: 0.111–3.52, mean 0.675 µg/cm²/day.
    https://doaj.org/article/d6a20737f7a240f09d289ad0de5752e9
14. Indoor and outdoor dust loading rates in Giza homes: indoor mean 1.58 g/m² per week (0.49–3.77).
    https://aabed.kau.edu.sa/Files/155/Researches/59705_30316.pdf
15. Roberts et al., Reducing dust, lead, dust mites, bacteria and fungi in carpets by vacuuming, 1999.
    https://pubmed.ncbi.nlm.nih.gov/10227868/
16. University of Georgia Extension C 1070, *Leave it at the door* (30–40 % of indoor dust from
    outdoors; first four steps). https://fieldreport.caes.uga.edu/publications/C1070/ ; track-in study:
    Hunt et al. 2006, https://pubmed.ncbi.nlm.nih.gov/16962161/
17. Lewis et al., house dust by particle size, *Environ. Health Perspect.* 1999.
    https://webarchive.library.unt.edu/eot2008/20090515060644/http://www.ehponline.org/members/1999/107p721-726lewis/lewis-full.html
18. EN 1154 *Building hardware — Controlled door closing devices* (closer sizes 1–7 by leaf width).
19. Blum CLIP top BLUMOTION hinges (integrated soft close, 107–155° opening).
    https://www.blum.com/eu/en/products/hingesystems/clip-top-blumotion/overview/ ; Blum TANDEMBOX runners
    (soft close, 30/65 kg). https://www.blum.com/eu/en/products/boxsystems/tandembox/tandembox-plus/overview/
20. ASTM F834 *Standard Consumer Safety Specification for Toy Chests* (lid support so the lid does not
    fall closed). Values as commonly summarized.
21. COCO 2017 class list (80 classes), https://cocodataset.org/#explore
22. Poly Haven API, model list with sizes in mm: https://api.polyhaven.com/assets?t=models
23. Google scanned objects for MuJoCo, commit 6ff8d27:
    https://github.com/kevinzakka/mujoco_scanned_objects/tree/6ff8d275cebfd5b47e49685e3cfbe64b20e49a3c/models
