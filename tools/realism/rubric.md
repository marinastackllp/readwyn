# Realism rubric of the 3D library

A vision model scores each screenshot of the 3D library against this rubric and against the reference photographs (`tools/realism/references.json`). The standard is a photograph of a real, lived-in Scandinavian library or reading room: pale wood, white walls and ceilings, daylight from windows, brass details, few objects.

The screenshot is from a 3D scene. It does not show a real building. Do not score how much the room looks like one of the reference photographs. Score how much the screenshot looks like a photograph of a real room, as the reference photographs are.

Score each part from 1 to 10. Use whole numbers.

| Score | Meaning |
|---|---|
| 10 | Indistinguishable from the reference photographs, also on close inspection. |
| 8 | At a glance, a viewer takes it for a photograph of a real room. Only close inspection shows that it is rendered. |
| 6 | It reads as a good architectural rendering. Nobody takes it for a photograph. |
| 4 | It reads as a 3D game or a simple real-time scene. |
| 2 | Flat, unlit, or obviously synthetic. |

## Parts

1. **light** — Light and bounce. Daylight comes in through the windows and bounces in the room. Corners, shelf backs, and the undersides of tables are softly darker. Pale wood warms the light near it. Sun patches have soft edges. At dusk, each lamp lights its own surroundings, and the room is darker but readable. Deduct for flat, even light everywhere, for light that comes from nowhere, and for black or burnt-out areas.
2. **shadows** — Shadows and contact. Every object touches its surface with a soft contact shadow. Nothing floats. Shadow edges soften with distance from the object. Deduct for any object that looks glued on or hovering, and for hard, aliased, or missing shadows.
3. **materials** — Wood, plaster, brass, wool, linen, glass, and ceramics. Each board has its own grain and tone. Edges are slightly rounded and catch the light. The floor has planks of varied tone and a soft sheen. Plaster has a fine texture. Brass has a soft patina. Fabric shows a weave up close. Deduct for flat colours, repeated textures, plastic-looking surfaces, and perfectly sharp edges.
4. **books** — Books on the shelves. Spines have varied heights, thicknesses, colours, and wear, as on a real shelf: neat but not perfect. Hardcover boards overhang the page block. Page edges look like paper. Titles are readable at the nearest distance. Deduct for identical books, books that float or intersect, and spines that look like flat stripes.
5. **objects** — Plants, prints, ceramics, furniture, and lamps. They vary and look real. One view never shows the same object twice. Plants have believable leaves. Prints look like real artworks. Deduct for repeated objects, low-detail shapes, and objects that do not sit on a surface.
6. **architecture** — Real details and proportions: skirting boards, window reveals with depth, door frames, ceilings with beams or light fittings, believable room sizes. Deduct for paper-thin walls, missing details, wrong scale, and faces that flicker or overlap.
7. **windows** — The view out of each window: trees, sky, and light that matches the time of day. Glass has faint reflections. Deduct for a flat colour, a blown-out white rectangle, or a view that does not match the light in the room.
8. **photo** — Reads as a photograph. The overall impression: exposure, tone, colour, depth, lens, and the absence of rendering artefacts (aliasing, shimmer, banding, noise, clipping). Deduct for anything that shows at a glance that the image is rendered.

## Answer

Answer with one JSON object and nothing else:

```json
{"light": 0, "shadows": 0, "materials": 0, "books": 0, "objects": 0, "architecture": 0, "windows": 0, "photo": 0, "notes": "one or two sentences: the largest defects that keep the scores down"}
```

If a part does not apply to a view (for example no window is in view), score it from what the view shows of that part, or give the score of the part "photo" when nothing of it shows.
