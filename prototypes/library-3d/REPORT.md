# Report: prototype of the 3D library

Date: 2026-10-19. Design: `docs/library/3d.md`. How to run the prototype: `README.md`.

The screenshots are in `.design-cache/library-3d/shots/` (ignored by git, because the nook shows the owner's books). The performance traces and the benchmark results are in `.design-cache/library-3d/`.

## Answers

### 1. Does the library look realistic and inviting with 22 books and with 10,000 books?

The owner decides. The material for the decision:

- Nook: `nook-overview.png`, `nook-shelf.png`, `nook-near.png`, `nook-chair.png`, `nook-find.png`.
- Home library: `home-overview.png`, `home-shelf.png`, `home-near.png`, `home-chair.png`, `home-ladder.png`.
- Hall: `hall-overview.png`, `hall-far.png`, `hall-room.png`, `hall-inside.png`, `hall-near.png`, `hall-table.png`, `hall-reading.png`, `hall-nave.png`, `hall-find.png`.

How the sizes came about:

1. The first version had a nook with one bookcase and a hall with 2 levels of small 3-bay alcoves. The owner found both rooms too small: an alcove felt like it could fit 2 people.
2. The second version made the rooms larger by adding shelves: a nook with a whole wall of shelving, and a hall with 3 levels of 8-bay alcoves (384 bays). Most of those shelves were empty. The owner did not want that: a larger library needs space to walk around, not more empty shelves.
3. The third version keeps the first nook as the nook (up to about 200 books). The wall of shelving becomes the home library, the next size (about 200 to 1,200 books). The hall has one level, a wide middle, and large book rooms of 7 × 6 m. A room has bays only where books stand.

What the prototype found:

- With 22 books, one bay looks styled when the books fill two shelves at eye height and the other shelves hold a few objects. In a wall of shelving, the books look best as one family on the shelf at eye height of each middle bay.
- With 10,000 books, the books fill 70 bays in 9 rooms, and every bay holds books. The tenth room is a reading room. A room with 8 bays and a reading table still leaves about 2.4 m between the benches and each side wall, and 1.5 m between the table and the back bays.
- Empty bays look unfinished, even with objects on them. Wall space without books looks kept with a large print or a plant.
- The light is soft and even. It has no global illumination: shadows are from the sun only, and the occlusion is baked. The rooms read as clean renderings more than as photographs. (This was the third version. The realism work later added baked global illumination, photo materials, and models: see "Realism" at the end.)

### 2. Can the user read the titles on the spines?

Yes, at the nearest distance. `hall-near.png` and `nook-near.png` are screenshots at 1440 × 900. The camera is 0.32 m (hall) and 0.42 m (nook) from the shelf front. The nearest possible distance is 0.28 m, the player radius. The titles and the authors are readable on spines of 13 mm and more.

Limits:

- A spine narrower than 13 mm (a paperback of fewer than about 200 pages) has one line with the title and the surname, at a small size. In the nook this applies to five books: No Longer Human, White Nights, Heaven, South of the Border, West of the Sun, and Tuesdays With Morrie. In `nook-near.png` these titles are readable, but small. From more than about 0.6 m they are hard to read, as on a real shelf.
- The spine texture has 96 × 512 px. Text on spines thicker than about 50 mm is a little soft.
- The atlas holds 336 spines. Beyond about 3 to 4 m, spines show their colour, bands, and a faint title strip only. At that distance a title cannot be read on screen anyway.

### 3. Does the scene stay smooth with 10,000 books?

Yes. Measured on this Mac (Apple M5), in Chrome 155 headless, with the GPU (ANGLE Metal), viewport 1440 × 900, with a DevTools performance trace (the recording of the performance panel). The benchmark (`bench=1`) walks along the hall and back for 8 s, then glides to two books in other rooms and takes them out. These numbers are for the third version.

| Scene | Pixel ratio | Part | Frames | Average | 95th percentile | Worst frame |
|---|---|---|---|---|---|---|
| Hall | 1.5 | Walk | 481 | 16.67 ms (60 fps) | 16.9 ms | 22.6 ms |
| Hall | 1.5 | Glide and take-out | 1,213 | 16.67 ms (60 fps) | 17.4 ms | 18.0 ms |
| Hall | 2.0 | Walk | 481 | 16.67 ms (60 fps) | 17.4 ms | 20.6 ms |
| Hall | 2.0 | Glide and take-out | 1,214 | 16.67 ms (60 fps) | 17.4 ms | 22.1 ms |
| Nook | 1.5 | Walk | 482 | 16.67 ms (60 fps) | 16.9 ms | 17.4 ms |
| Nook | 1.5 | Glide and take-out | 394 | 16.67 ms (60 fps) | 17.1 ms | 17.3 ms |
| Home library | 1.5 | Walk | 481 | 16.67 ms (60 fps) | 17.3 ms | 17.7 ms |
| Home library | 1.5 | Glide and take-out | 421 | 16.67 ms (60 fps) | 17.4 ms | 17.7 ms |

- No frame was dropped. A dropped frame would last 33 ms or more.
- Each trace has one long task of 130 to 190 ms at its very start. The call tree shows `CpuProfiler::StartProfiling`: the recording causes it, not the page. After it, the longest task on the main thread takes 8.1 ms at pixel ratio 1.5, and 31.8 ms once at pixel ratio 2.0 (no frame of the benchmark took longer than 22.1 ms).
- The spine worker has tasks of 25 to 65 ms, but they run on their own thread and do not delay a frame.
- The hall draws about 250,000 triangles in 25 draw calls. The 10,000 books are one draw call. The furniture, the plants, and the prints merge into one mesh for each material; before that, the hall needed 476 draw calls, mostly for the leaves of the plants.
- The walk and the two glides put about 4,700 spines into the atlas. On the main thread, the upload and the copy of a spine take about 0.05 ms.
- Without the frame rate limit, a few frames take several hundred milliseconds, because the CPU runs far ahead of the GPU and a GL call then waits. These spikes do not occur with the normal frame clock.

The measurement did not use a visible window at 120 Hz. The page caps its pixel ratio at 1.5 by default.

## Completion checks

| Check | Result | Evidence |
|---|---|---|
| The nook shows all 22 books in the order of `docs/library/3d.md`, in four family sections: Fiction (13), Speculative (5), Young readers (2), Nonfiction (2). Each section has its label. | Passed | `node prototypes/library-3d/check.mjs` checks the order and the counts. `nook-shelf.png` shows the sections, the bookends, and the four labels. `home-overview.png` shows them in the home library, one family in each middle bay. |
| No Longer Human stands pulled forward with a ribbon at 7 %. The 5 unread books have a paper slip. | Passed | `nook-shelf.png`, `nook-near.png`. `check.mjs` checks the statuses. |
| The grand hall shows 10,000 books in book rooms, with a sign on each room. | Passed | 10,000 books in 70 bays in 9 rooms, each with a sign. The tenth room is a reading room. `hall-overview.png`, `hall-room.png`, `hall-inside.png`, `hall-reading.png`. |
| At the nearest camera distance, the titles on the spines are readable on a screenshot at 1440 × 900. | Passed | `hall-near.png`, `nook-near.png`. |
| In each scene, the user can walk with W, A, S, D, look with the mouse, and jump with Space. The user cannot walk through a wall, a shelf, or furniture. | Passed | A scripted test stepped the player at 60 Hz into the walls, the bookcases, the ladder, the tables, the armchairs, the lamps, the plants, the benches, and the back bays and side walls of a room. The player stopped 0.28 m from each and was never inside a solid. A jump reaches 0.46 m. Mouse look needs pointer lock, which automation cannot grant; the owner checked it on the running page. |
| On this Mac, in Chrome, the grand hall keeps at least 60 frames per second while the user walks and while the camera glides. | Passed | See answer 3. No frame was dropped. |
| The search for a title glides the camera to its book, in each scene. | Passed | `nook-find.png` (No Longer Human), `hall-find.png` (a manga volume in a room 21 m from the start). 30 scripted glides from 5 places to books in other rooms passed through no solid. A click on a room sign glides into that room. A movement key stops a glide. |
| The owner judges the look of each scene from screenshots and from the running page. | Passed | The owner accepted the third version on 2026-10-19. Speed work and small changes of the look wait for the app. |

## Decisions of the prototype

The owner accepted these decisions with the look of the prototype. `docs/library/3d.md` keeps them.

1. **Sizes (decided by the owner).** The bay stays 0.9 × 2.2 m. The nook (one bay) holds up to about 200 books; the home library (a wall of shelving) holds about 200 to 1,200 books. The hall has one level and large book rooms. The library has bays only for its books: a larger library gets space to walk around, not more shelves.
2. **Sections in the hall take whole bays and run on.** A section takes whole bays. The sections run on from bay to bay and from room to room, so that no bay stays empty. The sign of a room names all its genres, on up to three lines, with the author range of a genre that spans rooms.
3. **Spare space.** Books spread evenly over the shelves of their section (about 86 % full), and the last shelf of a section is about half full. The rooms that the books do not need are reading rooms.
4. **Order of the rooms.** By distance from the entrance, the left room before the right room. Inside a room: the left wall from the mouth inward, the back wall, the right wall from the back outward, each bay from the top shelf down.
5. **The home library.** Each family stands on the shelf at eye height of its own bay, in the 4 middle bays.
6. **Thin spines.** Below 13 mm, one line with the title and the surname.
7. **Take-out.** The book slides out, then comes to 0.5 m in front of the camera with its cover toward the user. The pointer unlocks, so that the user can click the panel.
8. **Ribbon.** The book being read stands 4 cm forward, so that its ribbon hangs in front of the shelf edge.
9. **Bookends.** Thin dark steel, not brass, so that they do not compete with the brass labels.
10. **Generated library.** 2,497 authors; 38 % of the books are in a series; most authors have one to three books, and a few have up to 48. Titles come from the prototype's own word lists.

## What the app would need

- A spine atlas on the GPU, filled near the camera, with the spines drawn off the main thread. Writing into the atlas from the CPU stalls the frame (see `README.md`, "Known traps").
- Geometry kept small, and static furniture merged by material. The second version of the hall had 384 bays and 1.6 million triangles; the leaves of the plants alone needed hundreds of draw calls.
- Baked light: a shadow map computed once, an environment map of the room, and baked occlusion. The scene then costs little per frame.
- One instanced draw for all books, with a shader that draws the spine details. Picking by bay boxes, then book boxes.

## Step 1 of the plan: the gallery library and the floors of the grand hall

Date: 2026-10-19. The gallery library and the floors of the grand hall, designed in the prototype before the app. `README.md` tells how the gallery library, the floors, the stair, and the directories work. The screenshots are in `.design-cache/library-3d/shots/`: `gallery1201-*.png`, `gallery3000-*.png`, `gallery5000-*.png`, `hall60000-*.png`, `hall10000-*.png`, and the nook and the home library with generated books (`nook-150.png`, `nook-200.png`, `home-600.png`, `home-1200.png`, `home-22.png`).

### Counts

`node prototypes/library-3d/check.mjs` checks these counts and the rules of each tier.

| Books | Tier | Bays | Rooms or runs | Floors | Size |
|---|---|---|---|---|---|
| 22 | Reading nook | 1 | – | – | 2 shelves of books |
| 200 | Reading nook | 1 | – | – | 7 shelves, tight |
| 600 | Home library | 4 (the middle bays) | – | – | 28 shelves |
| 1,200 | Home library | 6, and 4 columns of the upper tier | – | – | 52 shelves |
| 1,201 | Gallery library | 9 | 4 runs | – | 9 × 18.1 m |
| 3,000 | Gallery library | 19 | 6 runs | – | 9 × 25.6 m |
| 5,000 | Gallery library | 31 | 8 runs | – | 9 × 31.3 m |
| 10,000 | Grand hall | 70 | 9 rooms (5 on each side) | 1 | 42.8 m |
| 40,000 | Grand hall | 242 | 31 rooms (8 on each side of each floor) | 2 | 71.7 m |
| 60,000 | Grand hall | 354 | 45 rooms (12 on each side of each floor) | 2 | 100.9 m |

### Decisions of this step

1. **Sections of the gallery take whole shelves, not whole bays.** The generated library has 26 genres. With whole bays, 1,201 books need 26 bays (one for each genre) and 5,000 books 42 bays, against the plan's 8 to 30. With whole shelves, they need 9 and 31 bays. A brass label on the shelf edge marks the start of each section.
2. **A full nook is tight.** The generated books are thicker than the plan's 200 books in a bay: 200 generated books take 6.0 m with the normal lean and gaps, and one bay has 5.9 m of shelf. A nook that does not fit with the full spare space lets the books stand almost straight with small gaps (4.8 m), and gives each section 1.2 cm of spare space.
3. **40,000 books need two floors.** They take 242 bays in 31 rooms. The plan estimated "about 30 rooms" on one floor, but a floor has at most 15 rooms on each side. The prototype follows the rule: two floors of 8 rooms on each side, in a hall of 72 m. With the generated books, the hall has one floor up to about 39,600 books (30 rooms).
4. **The stair is two flights side by side** with a landing at the end wall and a bridge across the void at each floor. The same plan repeats for each floor. Each flight has 16 steps of 15 cm and 30 cm. Ramps under the steps carry the player; a scripted walk at 60 Hz goes up and down both flights with at most 7.5 cm of height change in one frame, and never enters a solid.
5. **The hall with more than one floor is 13 m wide**, so that the void between the galleries of 3.4 m stays 6.2 m wide.

### Smoothness

Measured on this Mac (Apple M5), in Chrome headless with the GPU (ANGLE Metal), viewport 1440 × 900, with the benchmark of the page (`bench=1`: a walk along the hall, then two glides to far books). Five other headless pages of other sessions rendered WebGL on the same GPU during the measurements, so the numbers vary by about 2 ms from run to run. The 10,000-book hall, measured in the same conditions, is the reference.

| Scene | Pixel ratio | Part | Frames | Average | 95th percentile | Worst frame |
|---|---|---|---|---|---|---|
| Hall, 60,000 books, 2 floors | 1.0 (the default in headless Chrome) | Walk | 487 | 16.67 ms (60 fps) | 18.1 ms | 19.1 ms |
| Hall, 60,000 books, 2 floors | 1.0 | Glides (one to the upper floor, by the stair) | 2,414 | 16.67 ms (60 fps) | 17.6 ms | 22.0 ms |
| Hall, 60,000 books, 2 floors | 1.5 | Walk | 488 | 16.67 ms (60 fps) | 17.5 ms | 20.4 ms |
| Hall, 60,000 books, 2 floors | 1.5 | Glides | 2,414 | 16.67 ms (60 fps) | 18.0 ms | 33.2 ms |
| Hall, 10,000 books (reference) | 1.5 | Walk | 486 | 16.67 ms (60 fps) | 18.0 ms | 18.6 ms |
| Hall, 10,000 books (reference) | 1.5 | Glides | 1,214 | 16.67 ms (60 fps) | 17.8 ms | 21.2 ms |
| Gallery library, 5,000 books | 1.5 | Walk | 488 | 16.67 ms (60 fps) | 17.3 ms | 21.5 ms |
| Gallery library, 5,000 books | 1.5 | Glides | 884 | 16.67 ms (60 fps) | 17.1 ms | 25.6 ms |

- One frame of 33.2 ms in the glides of the 60,000-book hall at pixel ratio 1.5 is the only dropped frame. It came with an upload of 8 spines into the atlas. In earlier runs of the same build, the walk at pixel ratio 1.5 sometimes averaged 16.9 to 17.2 ms (a few dropped frames) while the other pages loaded the GPU: the 60,000-book hall has less margin than the 10,000-book hall.
- The hall with 60,000 books draws about 1.2 million triangles in about 63 draw calls; the gallery library with 5,000 books about 130,000 triangles in 28 draw calls.

- The GPU time of one frame of the 60,000-book hall (timer query) is about 13 ms at pixel ratio 1.5, against about 9.5 ms for the 10,000-book hall. The cost grows with the length of the hall: with the view clipped at 45 m, it is about 11.5 ms.
- Tiny triangles are the cost of a long hall, not the number of books. The 720,000 triangles of the 60,000 books cost less than 1 ms. Long boxes with many subdivisions (the floor, the plaster), the thin boards of distant bays, and the leaves of the plants cost more. The fixes: no subdivisions where the baked occlusion does not change, a coarse level of detail for the rooms beyond 16 m, lighter plants and balusters, and the books drawn after the walls.
- A depth pre-pass does not help: the GPU removes most hidden pixels itself.
- Each geometry uploads to the GPU when the scene opens (one render of everything into a small target), so that nothing uploads the first time it comes into view.

## Movement feel and the checks of the movement

Date: 2026-10-19. The rules: `docs/library/3d.md`, "Camera and movement", "Smoothness", and "Play sessions". `README.md` tells how the movement works ("Movement") and how to run the checks ("Checks of the movement").

### What changed

- The player and the world run without three.js (`src/player.js`, `src/world.js`), so that Node checks them. The movement runs in fixed steps of 1/240 s, and the view interpolates between two steps.
- W, A, S, D and the up and down arrow keys walk. The left and right arrow keys turn at 120°/s; they no longer walk sideways. Shift runs. Space jumps.
- The velocity follows the keys through a critically damped spring. The earlier first-order filter started each walk with the full acceleration (a jerk), and walked at 1.7 m/s and ran at 3.6 m/s.
- The collision is a circle against boxes, pushed out along the contact normal, so that the user slides along walls and around corners. The earlier movement tested one axis at a time.
- The ramps of the stair run from floor to floor, the feet stand on the point under the centre of the circle, and the eye follows the feet through a smoothed offset.
- The field of view comes from 75° horizontally: 51° vertically at 1440 × 900, against 62° before (82° horizontally). `fov=62` gives the earlier view.
- The glides of the nook and the home library go around the furniture. The end of a glide moves out of the solids. A glide slows down at corners, so that the view turns at most 4 rad/s. A movement key hands over the pose and the velocity of the glide.
- The solids of the scenes moved to `src/solids.js`, and the glide paths of the gallery and the hall to `src/views.js`. The scenes take them from there.

### Speeds and times

`node prototypes/library-3d/movement.mjs speed` measures the camera positions of each frame. The plan values are in brackets.

| Value | 60 Hz | 120 Hz |
|---|---|---|
| Walking speed (about 1.5 m/s) | 1.500 m/s | 1.500 m/s |
| Running speed (about 3 m/s) | 3.000 m/s | 3.000 m/s |
| Diagonal, walking and running | 1.500 and 3.000 m/s | 1.500 and 3.000 m/s |
| Time to 95 % of the speed (about 0.2 s) | 0.200 s | 0.200 s |
| Time to 99 % of the speed | 0.300 s | 0.283 s |
| Time to stop from a walk (about 0.15 s) | 0.150 s | 0.142 s |
| Time to stop from a run | 0.167 s | 0.167 s |
| Slide after the key comes up, walking and running | 7.2 and 14.6 cm | 7.2 and 14.6 cm |
| Acceleration of the first frame, and the peak | 2.3 and 14.1 m/s² | 1.0 and 14.3 m/s² |
| Turn rate of the arrow keys, time to 95 % | 120.0°/s, 0.167 s | 120.0°/s, 0.167 s |
| Jump height (0.46 m), time in the air | 0.460 m, 0.60 s | 0.460 m, 0.61 s |

The same walk at 60 Hz and at 120 Hz gives the same camera positions (a difference below 0.01 mm). The mouse turns exactly 0.0022 radians per pixel times the look speed, and the pitch stops at ±85°.

### Collision sweep

`node prototypes/library-3d/movement.mjs sweep` walks, runs, and strafes into every solid from 7 angles, from every reachable side. No walk failed a check. The deepest overlap with a solid was 0.76 mm.

| Scene | Solids | Walks | Deepest overlap |
|---|---|---|---|
| Nook, 22 and 200 books | 10 | 72 each | 0.37 mm |
| Home library, 600 and 1,200 books | 11 | 128 each | 0.76 mm |
| Gallery, 1,201 books | 24 | 582 | 0.06 mm |
| Gallery, 3,000 books | 35 | 851 | 0.25 mm |
| Gallery, 5,000 books | 48 | 1,144 | 0.11 mm |
| Hall, 10,000 books | 150 | 4,284, and 100 through doorways | 0.64 mm |
| Hall, 60,000 books, ground floor | 623 | 10,941, and 480 through doorways (both floors) | 0.46 mm |
| Hall, 60,000 books, first floor | 623 | 9,121 | 0.00 mm |
| Hall, 60,000 books, landing of the stair | 623 | 69 | 0.00 mm |

### Play sessions and random walks

`node prototypes/library-3d/movement.mjs traces fuzz` plays 10 traces (`traces/`) in their scenes at 60 Hz and at 120 Hz (122 sessions), and 6 random walks of 60 s in each of the 9 scenes. All pass. On the stair (trace `stairs`), the vertical acceleration of the eye is at most 10.0 m/s²; on flat floors, at most 0.6 m/s².

The checks found these defects. Each one is now a check or a trace.

1. The ramp of each flight started 7.5 cm above the floor, and the feet found the ground with a circle of 12 cm. The eye jolted at the foot and at the top of each flight (up to 24 m/s²). Fixed: ramps from floor to floor, the ground under the centre point.
2. The speed overshot to 4.1 m/s in the air after a jump while running: the spring changed its rate while it accelerated. Fixed: the speed never grows past the wanted speed.
3. A glide in the home library ended inside the foot of the ladder, and the player was then pushed out at 4.8 m/s. A glide also passed through the ladder. Fixed: the end of a glide moves out of the solids, and the glides of the nook and the home library go around the furniture.
4. A glide to a book of the upper tier of the home library ended 3.77 m above the floor in the Node paths, and the player fell. Fixed: the eye stays on the floor, as in the page.
5. The view of a glide turned up to 700°/s at its start, and a glide of a few centimetres turned 5.6° in one frame. Fixed: the view turns at most 4 rad/s, and a glide shorter than 0.6 m only turns.
6. The glide to the top floor of the 60,000-book hall reached 25 m/s in its middle (a cubic ease over 152 m). Fixed: a speed profile that accelerates at 2.5 m/s², cruises, and slows down where the path turns. That glide now takes 23.5 s (18 s before).

### Recorded runs

`run=tour` in headless Chrome with the GPU (Apple M5, ANGLE Metal), 1440 × 900, pixel ratio 1.5, 60 Hz. Other sessions rendered WebGL pages in headless Chrome on the same GPU during the runs; one GPU process of another session used more than 100 % CPU for hours. The table gives the best run of each scene. The movement checks passed in every run.

| Scene | Frames | Missed frames | Worst frame | Runs |
|---|---|---|---|---|
| Nook, 22 books | 1,266 | 0 | 16.8 ms | 4 runs, 3 with no missed frame |
| Nook, 200 books | 1,276 | 0 | 16.8 ms | 3 runs, 1 with no missed frame |
| Home library, 600 books | 1,394 | 0 | 16.8 ms | 2 runs, both with no missed frame |
| Home library, 1,200 books | 1,275 | 0 | 16.8 ms | 2 runs, both with no missed frame |
| Gallery, 1,201 books | 1,615 | 0 | 16.8 ms | 2 runs, both with no missed frame |
| Gallery, 3,000 books | 1,984 | 0 | 16.8 ms | 3 runs, 1 with no missed frame |
| Gallery, 5,000 books | 1,651 | 0 | 16.8 ms | 3 runs, all with no missed frame |
| Hall, 10,000 books | 3,366 | 0 | 16.8 ms | 4 runs, 1 with no missed frame; the best run with the final glides missed 1 frame (50 ms) |
| Hall, 60,000 books, ground floor | 8,118 | 148 | 50 ms | 3 runs, all with missed frames (148 to 596) |
| Hall, 60,000 books, first floor | 3,735 | 217 | 66.7 ms | 3 runs, all with missed frames (217 to 281) |

- The DevTools performance traces agree with the times between animation frames. The trace of the first floor of the 60,000-book hall has 281 late frames and 411 dropped frames of the compositor; the page measured the same 281 late frames. The traces of the nook with 22 books and of the gallery with 5,000 books have no dropped frame.
- The 60,000-book hall fails the plan's rule (no missed frame) in these conditions. The missed frames come in bursts of a few seconds where the view looks along the hall or the gallery: the GPU time of the long hall (about 13 ms per frame, see "Smoothness" above) leaves no margin for the load of the other pages. It is a cost of the rendering, not of the movement: the movement code takes about 0.005 ms per frame in Node (60,000-book hall, running).
- In the other scenes, a run that missed frames missed them in short bursts while the other pages loaded the GPU, and another run of the same scene passed.

## Realism

Date: 2026-10-20. The rules: `docs/library/3d.md`, "Realism checks", "The light", and "Smoothness". How it works and how to run the checks: `README.md`, "Realism".

### Result

The checks of the plan are not all met. The automatic checks pass and the frame rate holds, but no part of any view scores 8: the scores are 3 to 6. The rooms now read as good architectural renderings, not as photographs.

### Scores

`ryn-realism score` (`tools/realism`) with 3 runs for each screenshot (the median), on the 18 fixed views of `realism/views.json` in the Light and the Dark scheme. `realism/scores.json` holds these scores: the baseline for `ryn-realism check`. The screenshots are in `.design-cache/library-3d/realism/shots/`.

| View | Scheme | Light | Shadows | Materials | Books | Objects | Architecture | Windows | Photo |
|---|---|---|---|---|---|---|---|---|---|
| nook-overview | Light | 5 | 4 | 5 | 5 | 5 | 5 | 6 | 4 |
| nook-overview | Dark | 4 | 4 | 4 | 5 | 5 | 5 | 3 | 4 |
| nook-chair | Light | 6 | 5 | 5 | 5 | 5 | 5 | 6 | 5 |
| nook-chair | Dark | 5 | 4 | 5 | 5 | 5 | 5 | 4 | 4 |
| nook-near | Light | 4 | 4 | 4 | 5 | 3 | 4 | 4 | 3 |
| nook-near | Dark | 4 | 4 | 4 | 5 | 3 | 4 | 3 | 3 |
| home-overview | Light | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 4 |
| home-overview | Dark | 3 | 4 | 4 | 5 | 4 | 4 | 3 | 3 |
| home-chair | Light | 6 | 5 | 5 | 4 | 6 | 5 | 6 | 5 |
| home-chair | Dark | 5 | 4 | 5 | 4 | 5 | 5 | 4 | 4 |
| home-near | Light | 4 | 4 | 4 | 5 | 4 | 4 | 4 | 3 |
| home-near | Dark | 4 | 4 | 4 | 5 | 4 | 4 | 4 | 4 |
| gallery-overview | Light | 6 | 5 | 5 | 5 | 4 | 6 | 5 | 5 |
| gallery-overview | Dark | 5 | 5 | 5 | 5 | 4 | 6 | 5 | 5 |
| gallery-lounge | Light | 5 | 4 | 5 | 5 | 6 | 4 | 6 | 5 |
| gallery-lounge | Dark | 5 | 5 | 4 | 4 | 5 | 4 | 4 | 4 |
| gallery-table | Light | 6 | 5 | 5 | 5 | 4 | 5 | 6 | 5 |
| gallery-table | Dark | 5 | 4 | 5 | 4 | 4 | 5 | 5 | 4 |
| gallery-near | Light | 5 | 5 | 5 | 6 | 4 | 5 | 4 | 4 |
| gallery-near | Dark | 3 | 3 | 3 | 5 | 3 | 3 | 3 | 3 |
| hall-overview | Light | 6 | 5 | 5 | 4 | 4 | 6 | 5 | 5 |
| hall-overview | Dark | 4 | 4 | 4 | 3 | 4 | 5 | 3 | 3 |
| hall-inside | Light | 6 | 5 | 5 | 5 | 5 | 5 | 6 | 5 |
| hall-inside | Dark | 6 | 5 | 5 | 5 | 4 | 5 | 5 | 5 |
| hall-room | Light | 6 | 6 | 5 | 5 | 5 | 5 | 6 | 5 |
| hall-room | Dark | 6 | 5 | 5 | 5 | 5 | 5 | 4 | 5 |
| hall-near | Light | 4 | 4 | 4 | 5 | 4 | 4 | 4 | 3 |
| hall-near | Dark | 4 | 4 | 4 | 5 | 4 | 4 | 4 | 3 |
| hall-reading | Light | 5 | 4 | 4 | 4 | 5 | 4 | 6 | 4 |
| hall-reading | Dark | 5 | 4 | 5 | 4 | 5 | 4 | 5 | 4 |
| hall60k-upper | Light | 6 | 5 | 5 | 4 | 5 | 6 | 5 | 5 |
| hall60k-upper | Dark | 4 | 4 | 4 | 3 | 4 | 5 | 4 | 4 |
| hall60k-gallery | Light | 6 | 5 | 5 | 4 | 4 | 6 | 6 | 5 |
| hall60k-gallery | Dark | 4 | 3 | 4 | 3 | 4 | 4 | 4 | 3 |
| hall60k-stair | Light | 5 | 3 | 4 | 4 | 4 | 5 | 5 | 4 |
| hall60k-stair | Dark | 4 | 3 | 3 | 3 | 3 | 5 | 5 | 3 |
| Mean of all | | 4.9 | 4.3 | 4.5 | 4.5 | 4.4 | 4.8 | 4.6 | 4.1 |

Before this work (the shadow-mapped sun, baked occlusion, and procedural textures), the views scored 2 to 5. The scorer varies by about 1 between runs of one screenshot.

What the scorer still names, by frequency:

1. Light: even and flat; weak darkening in corners and at the backs of shelves. At dusk: lamps that light too little around them (better since the lamps light downward).
2. Books: clean, uniform blocks with flat spines; tidy rows; plain page blocks; the ribbons and slips look odd.
3. Materials: wood and plaster that look clean and smooth; sharp edges; floor planks that look repeated.
4. Objects and architecture: rooms that look sparse and symmetrical; repeated furniture and prints; plain ceilings.
5. Windows: views that look like flat backdrops.

What could reach 8, in the order of the expected gain: books with real variety (a few lying flat, gaps, bent and worn covers, varied page colours, cloth and paper texture in the normal), much more clutter of use in every room (papers, cups, coats, bags, stacks on the floor), ceilings and walls with detail (cornices, panels, vents, switches, cables), a sharper bake (smaller texels, more passes; the 60,000-book hall has 19.5 cm texels), and window views with depth (parallax layers, reflections of the room).

### Automatic checks

`node prototypes/library-3d/realism.mjs check`: 115 checks, all pass. `.design-cache/library-3d/realism/checks.json` holds the values.

| Check | Result |
|---|---|
| No repeated object (model, turn within 2°, size within 1.5 %) in a fixed view | Passes in all 18 views (up to 21 objects in one view). |
| No repeated object along recorded runs | Passes: nook `tour` (85 views), home library `tour` (94), gallery `gallery-aisles` (129), hall `tour` (176), 60,000-book hall `upper-floor` (58). |
| No floating object (a surface within 1 cm below) | Passes: 6 (nook), 32 (home), 38 (gallery), 48 (hall), and 208 (60,000-book hall) objects. |
| The image is darker at the base of the objects | Passes: 75 % or more of the visible objects in each view (65 objects in all). |
| No neighbouring boards, planks, or books with the same texture placement | Passes: up to 25,804 pairs of touching boards and 57,522 pairs of neighbouring books (60,000-book hall), 22,088 pairs of planks. |
| The window views have detail, by day and at dusk | Passes: 3.2 to 83 % of the window pixels on an edge by day, 16 to 70 % at dusk; a flat colour gives at most 1.7 %. |
| No edge shimmer in a slow turn | Passes: mean second difference 2.0 to 9.7 (limit 10), 99th percentile up to 82 (limit 120). |

### Frame times

`bench=1` at 1440 × 900, pixel ratio 1.5, headless Chrome with the GPU (ANGLE Metal), on this Mac. No frame was dropped.

| Scene | Scheme | Part | Average | 95th percentile | Worst frame |
|---|---|---|---|---|---|
| Hall, 10,000 books | Light | Walk | 16.67 ms (60 fps) | 17.4 ms | 17.7 ms |
| Hall, 10,000 books | Light | Glide | 16.67 ms (60 fps) | 17.3 ms | 18.0 ms |
| Hall, 10,000 books | Dark | Walk | 16.66 ms (60 fps) | 16.9 ms | 17.8 ms |
| Hall, 10,000 books | Dark | Glide | 16.67 ms (60 fps) | 17.2 ms | 17.5 ms |
| Gallery, 5,000 books | Light | Walk | 16.66 ms (60 fps) | 17.4 ms | 17.8 ms |
| Gallery, 5,000 books | Light | Glide | 16.67 ms (60 fps) | 17.4 ms | 17.7 ms |
| Gallery, 5,000 books | Dark | Walk | 16.66 ms (60 fps) | 18.4 ms | 18.7 ms |
| Gallery, 5,000 books | Dark | Glide | 16.67 ms (60 fps) | 18.2 ms | 18.7 ms |

The bake when a scene opens (once; IndexedDB keeps it): nook 2 s, home library 8 s, gallery with 3,000 books 12 s, hall with 10,000 books 37 s (54 s at dusk), hall with 60,000 books 92 s. A second visit reads the bake in about 2 s.

### Assets

186 files, 134 MB, all CC0 from Poly Haven, fetched by `tools/fetch-library3d-assets` into `.tools/library3d/` (not in git): 7 photo textures, 3 skies, 28 models.
