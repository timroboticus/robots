# Review of the room generator (ADR 0029), as the interior expert

What I reviewed: the clone `artifacts/clean/rooms` at `80f19b9`. I read the recipes
(`modules/objects/rooms/*.ron`), `src/rules.rs`, the parts of `src/furnish.rs` that place pieces,
mess and dirt, and `artifacts/rooms/rules.txt`. I did not open `rooms.png`. Instead I ran their
built example (`target/release/examples/rooms <type> <seed> --mess 2`) for seeds 1–40 of every type
(13 for the office) and counted what each room holds. I changed no code.

"Spec" below means `docs/rooms/rooms.md`, `mess.csv` and `assets.csv`.

## Summary

- The recipes copy the spec's numbers faithfully: sizes, groupings, clearances, mess items, homes
  and dirt zones. The dirt amounts per m² come out right (table below).
- The rooms are too empty. Many pieces with a high `p` are almost never placed: TVs in living rooms,
  kitchen tables, dishwashers, nightstands, wardrobes. Rooms have half the mess the spec asks for.
  This is the biggest problem for realism.
- P5 has a bug: it flags pieces that touch and never checks wide gaps. Kitchen 0 % is the bug.
- M8 (hall 0 %, child 75 %) and M9 (living 42 %) fail because of my rules, not the recipes. My totals
  contradict my own zone table. Fixes are below.

## 1. What the rooms hold (mess level 2, 40 rooms each)

Share of rooms that have the piece, against the recipe's `p`:

| Room | Piece | Recipe p | Placed | Verdict |
| --- | --- | --- | --- | --- |
| living | tv bench / tv | 0.8 / 0.95 | 0.07 / 0.05 | broken: a living room without a TV is rare |
| living | rug | 0.7 | 0.07 | broken |
| living | plant / floor lamp | 0.6 / 0.6 | 0.12 / 0.23 | low |
| living | remote (mess) | 0.9 | 0.07 per room | follows from the missing TV bench |
| kitchen | kitchen table + chairs | 0.7 | 0.07 | broken |
| kitchen | dishwasher | 0.75 | 0.07 | broken |
| bedroom | nightstand | 0.85 | 0.00 | broken |
| bedroom | wardrobe | 0.85 | 0.20 | broken |
| bedroom | chest of drawers | 0.6 | 0.45 | low |
| child | cube shelf / toy box / chest / laundry | 0.8 / 0.6 / 0.8 / 0.5 | 0.47 / 0.30 / 0.30 / 0.12 | low |
| child | desk | 0.4 | 0.03 | broken |
| hall | bench / wardrobe | 0.5 / 0.5 | 0.07 / 0.05 | broken |
| office | pedestal | 0.6 | 0.08 | broken |
| office | monitor / lamp / waste basket | 0.8 / 0.7 / 0.9 | 0.62 / 0.54 / 0.69 | low |

Things out of place per messy room, against the spec's totals:

| Room | Spec (messy) | Measured mean (min–max) | Main shortfall |
| --- | --- | --- | --- |
| living | 8–20 | 6.0 (1–15) | remote 0.07, bowls 0.2, toys 0.1 |
| kitchen | 10–25 | 6.7 (2–11) | cutlery 0.9 (expected ≈ 4), pans 0.1, food 0.1, no bottles |
| bedroom | 8–25 | 0.9 things + 2.9 clothes | books 0 (no nightstand), garment cap 5 |
| child | 15–50 | 9.3 (1–22) | small toys 2.9, blocks 2.4 |
| hall | 6–20 | 4.4 (0–10) | shoes 3.5 (spec 4–16 single shoes), bags 0.25, jackets 0.1 |
| office | 8–30 | 8.8 (2–17) | fine |

Dirt, mean over the whole floor: living 0.33, kitchen 0.87, bedroom 0.55, child 1.26, hall 4.1,
office 0.48 g/m². These match the spec's zones. Keep them.

### Why pieces go missing (from the code)

1. **Placement order and fixed anchors.** `place()` tries a piece 60 times and then drops it. A piece
   tied to another (`Facing`, `Beside`, `Under`) only moves around a partner that is already fixed.
   The TV bench must sit within ±0.15 m of straight across from the sofa. If that wall has the door,
   a window or a door's free area, all 60 tries fail and the TV is gone for good.
2. **The bed's side zones cover the nightstand's place.** `bed_sides` keeps a 0.6 m strip along the
   whole length of both sides. A nightstand at the head stands in that strip, so it never fits. This
   is my spec's fault: the 0.6–0.7 m free zone beside a bed is for the part of the side that is not
   taken by the nightstand.
3. **The first failure ends the item.** In `mess()`, `if !done { break; }` stops the whole item
   (for example all 6–14 toys) as soon as one thing fails 40 tries. Most of the toy shortfall comes
   from this, not from the lower counts.
4. **A home that is missing drops the item.** Remotes need a TV bench, and books in the bedroom need a
   nightstand. Bottles need the fridge, which is out of reach (more than 22 N), so they never appear.
5. **Kitchen tables cannot fit.** The table needs 0.81 m behind every chair plus a 1.07 m work
   aisle. A 2.2–2.6 m wide kitchen with a 0.6 m run cannot hold that. Real small kitchens push the
   table's short end or long side against a wall (spec 3.4: "side without seats … flush to the
   wall"), with 2 chairs.
6. **Short runs are too short for the landing rules.** A one-wall run needs about fridge 0.6 +
   landing 0.38 + sink 0.6 with 0.6/0.45 landings + hob 0.6 with 0.3/0.38 = about 3.8 m with a
   dishwasher. `counter_m` is 2.4–4.2. NKBA's landings are a US standard for full-size kitchens; small
   European kitchens break them.

## 2. Rule changes

| Rule | Problem | Change | Where |
| --- | --- | --- | --- |
| P5 | **Bug.** `if !a.rect.meets(&b.rect, 0.03) \|\| a.rect.meets(&b.rect, -0.003) { continue }` skips every pair farther than 0.03 m apart, then flags every pair that touches. So it flags kitchen modules side by side, toy bins side by side, a bookcase against a sofa, and never sees a 0.2 m dust pocket. | Skip pairs with gap ≤ 0.03 (`a.rect.meets(&b.rect, 0.03)`) or gap ≥ 2r + 0.05 (`!a.rect.meets(&b.rect, 2r + 0.05)`); flag what remains. | `src/rules.rs`, the P5 loop |
| P5 | Pieces in a group are close by design: nightstand–bed 0.02–0.08, side table–sofa 0.03–0.12, coffee table–sofa 0.36–0.45, pedestal–desk, waste basket–desk, chair–table. My spec (3.1–3.3) and P5 contradict. | Exempt a pair when one piece was placed relative to the other, as `seated()` does for chairs. The rules don't see `Furnisher::group`, so store the partner on `Furniture` (for example `partner: Option<usize>`). | `src/rules.rs` |
| P5 | Pieces that do not stand on the floor (a hanging mirror, coat rail) and pieces on legs whose under-gap the vacuum reaches (`under_m ≥ 0.08`) do not make dust pockets. | Leave them out of `fixed`. | `src/rules.rs` |
| P5 (wall) | `wall_gap` takes the nearest wall to any corner, so a piece 0.1 m from a side wall is flagged even when its back is on its own wall. | Measure the back gap (`back_gap`) for pieces with `wall_gap_m`. Check side walls only if the side gap is 0.03–0.45 **and** the piece is taller than 0.3. | `src/rules.rs` |
| M8 | My total cap (15 g per 10 m², that is 1.5 g/m² on average) contradicts my zone table. A hall's entry zone (≈ 1.6 m² × 6 g/m²) plus doormat (0.5 m² × 20 g/m²) is already 20 g on 5 m². A child's rug and play area make 14–18 g on 9 m². | Keep the per-zone check. Replace the total with a mean per room type: living, bedroom, office ≤ 1.5 g/m²; kitchen, child ≤ 3 g/m²; hall ≤ 12 g/m² (est.). Better: put `max_mean_g_m2` in each recipe. | `src/rules.rs`, recipes; spec 9 M8 (updated) |
| M9 | ≤ 0.3 of loose things belonging in another room. My own mess.csv gives a living room ≈ 2.3 cups + 1.2 plates + 0.75 bowls out of ≈ 9 things, which is about 0.5. Real living rooms are like that. The rule's purpose (tasks finish in the room) is already met by the "to the kitchen" tray (F11). | Raise to ≤ 0.6, or drop M9. | `src/rules.rs`; spec M9 |
| F6 / C6 | The free strip beside a bed should start after the nightstand. | Bed side zones start 0.50 m from the head wall (nightstand depth 0.35–0.45 + 0.05). Keep 0.6 m wide. | `src/furnish.rs` `bed_sides`; spec 3.2 (updated) |
| F9 | Landing areas make short runs impossible. | For runs < 3.6 m: landings are a should, with minimums sink 0.45 one side + 0.30 other, hob 0.30 both sides, fridge 0.30 (est.). Count the dishwasher's top as landing (it is under the worktop). | `src/rules.rs`; spec 3.5 |

## 3. Recipe changes

| File | Field | Now | New | Why |
| --- | --- | --- | --- | --- |
| `living.ron` | order of `furniture` | sofa, tv bench, … | place "sofa" and "tv bench" as a pair: choose two opposite walls first, then put the sofa and the bench across from each other; retry the pair, not only the bench | TV is in 5 % of rooms instead of 95 % (generator change in `place()`/`Spot::Facing`) |
| `living.ron` | tv bench `place` `distance` | (1.25, 3.05) | derive from the screen: fronts distance in [1.2·d − 0.45 − bench depth, 2.5·d − 0.45 − bench depth] | a fixed range lets a 43" TV be placed where F3 then rejects it |
| `living.ron` | sofa `place` | `Wall` | `Wall` 0.75, `Free` 0.25 (back to the room, facing the TV, ≥ 0.9 walkway behind) | spec 2.1: sofas also stand free; this gives the TV pair more chances |
| `living.ron` | armchair `place` | `Wall` | near the coffee table: 0.3–1.0 from its edge, turned 30–90° toward the sofa | spec 3.1; an armchair against a far wall is not a seating group |
| `living.ron` | rug | p 0.7 placed 0.07 | after the coffee table, allow the rug under the coffee table + sofa front legs only (sofa, side table and armchairs already allowed); allow rug edges 0.10–0.60 from walls in rooms under 20 m² | rug is too rare |
| `living.ron` | remote `homes` | `tv bench` | `tv bench` 0.7, `coffee table` 0.3 | a remote should exist when a TV exists, even without a bench |
| `kitchen.ron` | kitchen table `place` | `Free` | 0.6 `Wall` (long side or short end to the wall, 2 chairs on the free sides), 0.4 `Free` (only if the room is ≥ 3.0 m wide) | small kitchens put the table against the wall; table now in 7 % of kitchens |
| `kitchen.ron` | `counter_m` | (2.4, 4.2) | (2.4, 5.5) for L and U shapes; one-wall stays ≤ the wall length − door zone | longer runs fit a dishwasher |
| `kitchen.ron` | bottle `homes` | fridge 1.0 | counter 0.5, cupboard 0.5 | fridge is out of reach (ADR 0029), so bottles never appear |
| `kitchen.ron` | food package `homes` | cupboard 0.7, fridge 0.3 | cupboard 1.0 | same |
| `kitchen.ron` | dirt `Tops` | (0.5, 1.0, 3.0) crumbs on every top ≥ 0.3 m | crumbs only on the worktop (new area `Worktop`); `Tops` with (0.03, 0.1, 0.2) dust for the others | crumbs on top of the fridge and wall cabinets are not real |
| `kitchen.ron` | dirt `Front("sink")`, `Front("hob")` | (1, 3, 5) each, on top of `Front("counter")` (1, 2, 5) | (0.5, 1.0, 2.0) as extra, if the zones add | in front of the sink the sum is now 5 g/m² typical and up to 10, above the spec's 1–5 |
| `kitchen.ron` | chairs | never pulled out | mark chairs placed `Around` a table as `loose`, so `furniture_state` pulls them out | `furniture_state` moves only loose pieces; only the office chair is loose. Spec: 80 % pulled out when messy |
| `bedroom.ron` | wardrobe `rows` | 3 tiers of 2 doors | `[(Doors(2), 1.0)]` full height, bar handle from 0.75 to 1.15 (centre 0.95) | a six-door wardrobe is unusual; a long bar handle keeps it in reach |
| `bedroom.ron` | wardrobe `place` | `Wall` | `Wall` or beside the bed on the head wall (0.5 m past the nightstand), placed before the chest of drawers | wardrobe in 20 % of bedrooms instead of 85 % |
| `bedroom.ron` | book `homes` | nightstand | nightstand 0.6, chest of drawers top 0.4 | no nightstand means no books |
| `child.ron` | small toys `count` | (6, 14) | (10, 24), and keep placing after a failure (see 1.3) | measured 2.9 per room; spec 10–30 |
| `child.ron` | blocks `count` | (6, 16) | (10, 20) | measured 2.4; blocks are small and cheap |
| `child.ron` | furniture order | bed, cube shelf, toy box, toy bin, bookshelf, play table, desk, chest, laundry, rug | bed, chest, cube shelf, toy box, laundry, desk, play table, rug, bookshelf, toy bins | required storage first; free-floor pieces last |
| `hall.ron` | shoes `count` | (4, 10) | (6, 14) single shoes (3–7 pairs) | spec 2–8 pairs; measured 3.5 shoes |
| `hall.ron` | bench `place` | `NearDoor(within: 2.0)` | `Wall`, prefer within 2.0 of the front door | bench in 7 % of halls; it is also the home for bags and jackets, so without it they vanish |
| `hall.ron` | bag `homes` | bench, hall table | bench 0.6, floor beside the shoe rack 0.4 (a home "bag spot", a 0.5 × 0.4 floor area) | bags stay in the hall but need a home that always exists |
| `hall.ron`, `bedroom.ron` | mirror | stands on the floor | hang it: bottom 0.9–1.2 m, `base_m > 0`; no front zone | `ornate_mirror_01` is a wall mirror (0.49 × 0.03 × 0.74); on the floor it trips P5 |
| `office.ron` | pedestal `place` | `Under(of: "desk")` | `Under` 0.6, `Beside(of: "desk")` 0.4 | measured 0.08 |
| all | `messy_total` | spec totals | keep, but add a "placed / wanted" count to `rules.txt` per item and per piece | the report shows rules only; presence is what is wrong |

## 4. Clothes stand-ins (jacket as T-shirt, scarf as dish towel)

Good enough for the first version, if size and mass are right. Now `garment_size` gives:

| Garment | Now: heap, mass | Real (est.) | Change |
| --- | --- | --- | --- |
| Jacket (as T-shirt) | 0.45 × 0.35, 0.15 kg | flat 0.55 wide × 0.70 long; heap 0.40–0.55 across, 0.10–0.20 high; 0.6–1.2 kg (rain jacket 0.3) | Scale the T-shirt cloth to 0.55 × 0.70 and 0.8 kg, stiffer bending. |
| Scarf (as dish towel) | 0.30 × 0.20, 0.07 kg | flat 0.20–0.30 × 1.5–1.8; 0.10–0.25 kg | A rectangle like the towel, 0.25 × 1.6, 0.15 kg. It is the towel cloth with another size. |
| Towel (bedroom, bath) | 0.35 × 0.30, 0.23 kg | flat 0.70 × 1.40; 0.4–0.7 kg | Bath towel 0.5 kg. |
| Towel (kitchen, dish) | same 0.23 kg | flat 0.45 × 0.70; 0.05–0.10 kg | Separate kind or a size field: 0.08 kg. |
| Trousers | 0.40 × 0.30, 0.31 kg | jeans 0.5–0.7 kg, chinos 0.3–0.4 | 0.45 kg. |
| Shirt, sock, blanket | 0.15, 0.02, 0.49 kg | 0.15–0.20, 0.02–0.04, throw 0.6–1.0 | Blanket 0.8 kg; the others are fine. |

Clothes are capped at 5 per room (`config.garments`), and socks count toward the cap. A messy
bedroom in the spec has 8–20 garments. Cloth that has settled costs nothing when it sleeps. So cap
on cloth that moves, or on total cloth vertices, not on the count. Socks could use a coarse mesh.
That is for the engine and physics team.

## 5. Open questions for the coordinator

1. Should the report (`rules.txt`) also give presence per piece and per mess item? The rules all
   pass while the rooms are half empty. A check "realized share ≥ 0.7 × recipe p" would catch this.
2. Doors are pushed by the leaf because the handle (0.95–1.05 m) is above the reach band. Fine for
   swinging doors without a latch. If latches come later, the robot needs a higher reach or lever
   handles at ≤ 0.90 m (some accessible homes have 0.80–0.90).
3. Fridge: the 20–60 N seal force is my estimate. Real fridges with magnetic gaskets need about 20–40 N
   at the handle (est.). If the robot can pull 30 N, the fridge could be a home again.

The spec corrections (P5, M8, M9, bed side zones, F9 landings for short runs) are already in
`rooms.md`, in the same commit as this review.
