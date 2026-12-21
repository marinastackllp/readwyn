# Prototype: the 3D library

A web page that lets the user walk through a library that holds their books. It has the four tiers of the 3D library: the reading nook, the home library, the gallery library, and the grand hall. The nook and the home library show the owner's 22 books; the gallery library and the grand hall show generated books. Any tier can show generated books, and `scene=auto` chooses the tier from the number of books. It uses three.js 0.170.0 from a CDN. It needs no build step. It does not touch the Rust code.

`docs/library/3d.md` gives the design of the 3D library. `REPORT.md` gives the results of the prototype.

## Run it

1. Make sure that `.design-cache/spines/data/books.json` and `.design-cache/spines/data/covers/` exist. Without `books=N`, the nook and the home library read the owner's books from there. The folder is ignored by git.
2. Start the server from the repository root:
   ```bash
   prototypes/library-3d/serve 8740
   ```
   The server serves the repository root, because the page reads `.design-cache/`. It sends `Cache-Control: no-store`, so a reload always gets the current scripts.
3. Open http://localhost:8740/prototypes/library-3d/ in Chrome.

The page needs a network connection for three.js and three-mesh-bvh (jsDelivr) and the fonts (Google Fonts).

The photo textures, the skies, and the models are not in git. Run `tools/fetch-library3d-assets` once: it downloads them into `.tools/library3d/` (186 files, 134 MB) and checks each file against its SHA-256. Without them, the page falls back to the procedural textures and objects and to the light of the earlier prototype (see "Realism").

## Controls

| Input | Action |
|---|---|
| W, S, up arrow, down arrow | Walk forward and back. |
| A, D | Walk to the left and to the right. |
| Left arrow, right arrow | Turn to the left and to the right, at 120°/s. |
| Mouse | Look. A click on the scene locks the pointer. Esc releases it. |
| Space | Jump (0.46 m). |
| Shift | Run. |
| Click on a book | Take the book out of the shelf. The crosshair marks the book. |
| Click on a room sign, a run sign, or a line of a directory | Glide to that room (grand hall) or run (gallery library). |
| / | Open the search field. Type a title, then press Return. |
| Esc, a movement key, or a click on the scene | Put the book back. |

A movement key stops a glide. The user then walks on from the place, the direction, and the speed of the glide.

## URL options

| Option | Effect |
|---|---|
| `scene=nook`, `scene=home`, `scene=gallery`, or `scene=hall` | The scene at start. |
| `scene=auto` | The tier for the number of books (`books=N`, else the owner's 22 books): 1–200 nook, 201–1,200 home library, 1,201–5,000 gallery library, 5,001 and more grand hall. |
| `books=N` | The number of generated books. Without it, the nook and the home library show the owner's 22 books, the gallery library 3,000 books, and the grand hall 10,000 books. The gallery gets longer and the hall gets more rooms and floors with more books. |
| `view=NAME` | A fixed camera for screenshots. Nook: `overview`, `shelf`, `near`, `chair`. Home library: `overview`, `shelf`, `near`, `chair`, `ladder`. Gallery library: `overview`, `run`, `near`, `aisle`, `table`, `lounge`, `back`, `window`. Hall: `overview`, `far`, `room`, `inside`, `near`, `table`, `reading`, `nave`, `directory`. Hall with more than one floor, also: `up` (the galleries from the ground floor), `gallery`, `upper`, `stairfoot`, `stair`, `landing`, `bridge`, `stairdir` (the directory of the ground floor), `floordir` (the directory of the first floor). |
| `find=TITLE` | Glides to the first book whose title starts with or contains TITLE, then takes it out. |
| `dpr=N` | The pixel ratio of the renderer. The default is the device pixel ratio, at most 1.5. |
| `budget=N` | The number of spine textures to put into the atlas per frame (default 8, at most 12). |
| `tone=NAME` | A three.js tone mapping, for example `ACESFilmicToneMapping`. The default is `NeutralToneMapping`. |
| `bench=1` | Runs the benchmark: a walk, then two glides. The result goes to `window.__bench` and the console. |
| `run=NAME` | Plays the trace `traces/NAME.json` in real time, measures every frame, and checks the movement of every frame. The result goes to `window.__run` and the console. See "Checks of the movement". |
| `start=ANCHOR` | With `run=`: the place where the trace starts, instead of the start of the trace. For example `start=gallery1` starts on the first floor of the hall. `src/trace.js` (`anchors`) lists the anchors of each scene. |
| `look=N` | The look speed of the mouse: N times 0.0022 radians for each pixel (default 1). |
| `hfov=N` | The horizontal field of view in degrees (default 75). The vertical field of view follows from the window, between 45° and 62°. |
| `fov=N` | The vertical field of view in degrees, instead of `hfov`. `fov=62` gives the field of view of the earlier prototype. |
| `noworker` | Draws the spines on the main thread, without the worker. |
| `debug=collide` | Draws the solids of the collision world: walls in red, walkable solids in green. |
| `scheme=dark` | The Dark scheme: dusk. The windows show a deep blue evening, the lamps are lit, and the light is baked again for the lamps. The Day and Dusk buttons of the bar load the page with this option. The default is `scheme=light` (day). |
| `accent=NAME` | The accent colour of the slips of Next up books: `cobalt` (default), `mint`, `ember`, `lime`, `magenta`, or a hex colour. |
| `hud=0` | Hides the bar, the help, and the start card, for screenshots. |
| `view=cam:X,Y,Z,YAW,PITCH` | A free fixed camera: the feet at X, Y, Z, and the view direction in radians. |
| `gi=0` | Turns off the baked light, the photo materials, and the models: the light of the earlier prototype (a shadow-mapped sun and baked occlusion). |
| `bakepasses=A,B,C` | The passes of the three phases of the bake (default `6,10,40`). |
| `bakecache=0` | Bakes again instead of reading the bake from IndexedDB. |
| `dof=0` | Turns off the depth of field. |
| `post=0` | Renders straight to the screen without the image passes (no occlusion, no bloom, no AgX). |
| `msaa=N` | The samples of the multisampled main target (default 4). |
| `ao=0`, `ao=show` | Turns off the screen-space occlusion, or shows only the occlusion. |
| `bloom=0` | Turns off the bloom. |
| `gidebug=1` | Shows the baked light on grey surfaces. `gidebug=atlas&atlasview=X,Y,ZOOM` shows the light-map atlas. |
| `nofilter`, `nocull`, `skyconst`, `keepbake`, `nan=1` | Debugging of the bake: no denoiser, no culling of hidden faces, a constant sky, keep the bake targets, and NaN pixels in magenta. |

## Files

| File | What it does |
|---|---|
| `index.html` | The page, the import map, the overlay (start card, crosshair, search, book panel). |
| `serve` | Starts the local server without caching (`tools/serve`). |
| `check.mjs` | Checks the data rules in Node: the generator, the order of the 22 books, and the plans of the four tiers for 22 to 60,000 books. Run `node prototypes/library-3d/check.mjs`. |
| `movement.mjs` | Checks the movement in Node: the speed check, the collision sweep, the play sessions, and random walks. See "Checks of the movement". |
| `frames.mjs` | Counts the dropped and late frames in DevTools performance traces of recorded runs. |
| `traces/` | The recorded input traces of the play sessions and of the recorded runs. |
| `src/main.js` | Renderer, scenes, input, search, selection, frame loop, benchmark. |
| `src/genres.js` | The five genre families, their genres, and Other. |
| `src/order.js` | The order of the books. |
| `src/generate.js` | The generator of the 10,000 books, and the spine styles of each genre. |
| `src/owner.js` | Loads the 22 books, their fixed genres, formats, and spine materials, and samples spine colours from the covers. |
| `src/physical.js` | The size of a book from its format and its page count. |
| `src/plan.js` | The plans of the four tiers, without three.js: the tier for a number of books, where each bay stands, where each book goes, the signs, the directories, and the glide path of the hall. Node runs it (`check.mjs`). |
| `src/layout.js` | Puts sorted books on shelves: the nook sections, sections of whole shelves, and the runs of the hall. Without three.js. |
| `src/dims.js` | The sizes of a bay, without three.js. |
| `src/bay.js` | One bay: 0.9 m wide, 2.2 m tall, 0.32 m deep, 7 shelves, with baked occlusion. A coarse version without subdivisions for distant rooms. |
| `src/books.js` | All books as one InstancedMesh, the book shader, the slips and ribbons, picking, and the spine atlas. |
| `src/spines.js` | Draws spines, covers, and brass plates on canvases. |
| `src/spine-worker.js` | Draws spines in a Web Worker, on an `OffscreenCanvas`, with its own copy of the fonts. |
| `src/nook.js`, `src/home.js`, `src/gallery.js`, `src/hall.js` | The four scenes. |
| `src/furniture.js`, `src/decor.js` | Materials, furniture (also reading tables with benches or chairs, table lamps, pendants, balusters), and the instanced objects of empty shelves. |
| `src/plates.js` | Brass plates (labels, signs, directories) packed into a few texture pages, with invisible planes for picking. |
| `src/textures.js` | Procedural textures: birch, oak floor, plaster, wool, linen, sky, the view out of a window, and the atlas of prints. |
| `src/bake.js` | The floor occlusion, baked once from a height map. |
| `src/world.js`, `src/player.js` | The solids for walking and their queries, and first-person movement. Without three.js: Node runs them. |
| `src/solids.js` | The solids of each scene, the spawns, and the rooms of the nook and the home library. The scenes take their world from here. Without three.js. |
| `src/glide.js`, `src/views.js` | The camera glide, and the glide paths of each scene. Without three.js. |
| `src/trace.js` | The player of the traces, the anchors of each scene, and the checks of each frame. Without three.js: Node and the page use it. |
| `src/select.js` | The book that slides out. |
| `realism.mjs` | The realism checks in headless Chrome: screenshots of the fixed views for the scorer, and the automatic checks. See "Realism checks". |
| `realism/views.json` | The fixed views of the realism checks. |
| `realism/scores.json` | The recorded realism scores: the baseline for `ryn-realism check` (`tools/realism`). |
| `src/assets.js` | Loads the photo textures, the skies, and the models from `/.tools/library3d/`. |
| `src/gi.js` | The bake of the light on the GPU: the light-map atlas, the path tracer, the denoiser, and the cache. |
| `src/look.js` | The materials that read the bake, the window views, the schemes, and the image passes (occlusion, bloom, AgX). |
| `src/props.js` | The objects from models: plants, vessels, baskets, armchairs, side tables, pillows, and small things on tables. Each placement is logged for the checks. |
| `src/things.js` | Procedural objects: an oak chair, an open book, a stack of books. |
| `src/details.js` | Skirting boards, radiators, sockets and switches, ceiling lights, a smoke detector. |
| `src/contact.js` | The contact shadows: soft dark rectangles at the base of furniture and objects. |
| `src/realism.js` | The automatic realism checks inside the page. `realism.mjs` loads it. |

## How the scenes work

### Order and sections

- The books are sorted by genre family, genre, author surname, and then by blocks of one author. A series is one block with the year of its first book. A series stays in the genre of its first book.
- The tier comes from the number of books (`src/plan.js`): 1–200 nook, 201–1,200 home library, 1,201–5,000 gallery library, 5,001 and more grand hall. `scene=auto` uses it.
- The nook is a small room with one bay. Each genre family is one section, closed by a bookend, with a brass label on the shelf edge. The books start on the shelf at eye height (shelf 5 of 7 from the bottom), then go to the shelves below it, then to the shelves above it. A section shares a shelf with the section before it if it fits there with its spare space (25 % of its length, at least 7 cm). Otherwise it starts on the next shelf. A section longer than the rest of its shelf runs on to the next shelf. If the books do not fit with this spare space (about 200 books), the layout is tight: each section keeps 1.2 cm of spare space, starts on the same shelf when its first book fits, and the books stand almost straight. The shelves without books hold a plant, vases, a framed print, a bowl, and linen boxes.
- The home library is the size after the nook. It is a room of 6.0 × 5.2 m with a ceiling of 3.4 m. Its north wall is shelving from the floor to the ceiling: 6 bays and an upper tier above them, with a brass rail and an oak ladder. Each genre family is one section with a label; a section takes whole shelves. The sections run from the left bay to the right bay; in each bay, the books start at the top shelf that the user can reach (shelf 7) and go down. If the sections fit in 4 bays (about 600 books), they stand in the 4 middle bays and the outer bays hold only objects. Else they take the 6 bays from the left. The upper tier (three shelves at 2.2, 2.6, and 3.0 m in each column) holds books only when the 6 lower bays are full. The shelves without books hold objects. The owner's 22 books stand in the left middle bay, one family on each shelf from shelf 7 down.
- The gallery library is one long, tall room, 9 m wide, with a white ceiling of 5.8 m under oak beams. Runs of up to 4 bays stand along both long walls, between tall windows (0.55 to 4.75 m) with oak frames. Reading tables of oak with chairs stand in the middle, one opposite each run of the left wall, under brass pendants. Two armchairs, a side table, a floor lamp, and a rug stand by the tall window of the far wall. Large plants stand in the corners; large prints hang by the door and by the armchairs. The view out of the windows is a procedural picture of birches, spruces, and a meadow.
- The gallery has bays only for its books: each genre is one section, and a section takes whole shelves, filled to about 86 % (whole bays would need one bay for each genre: 26 bays for 1,201 books). The sections run on from shelf to shelf and from bay to bay. The last bay can have empty lower shelves; they hold objects. A larger library gets a longer room: 1,201 books need 9 bays (18.1 m), 3,000 books 19 bays (25.6 m), 5,000 books 31 bays (31.3 m).
- The order of the bays in the gallery: the left wall from the entrance to the far end, then the right wall from the far end back to the entrance. So each wall reads from left to right, and the walk goes in along one wall and back along the other. Each bay is read from the top shelf down. A brass label on the shelf edge marks the start of each section. A brass sign above each run names the genres of the run, with the author range of a genre that spans runs (the rule of the room signs of the hall).
- No aisle of the gallery is narrower than 2.5 m: 3.1 m between the tables and the runs, 2.7 m or more between two tables, and 2.75 m from the armchairs to the long walls. `check.mjs` checks it.
- The hall has a middle that is 10 m wide (13 m with more than one floor) and 11 m high with one floor, with clerestory windows, long reading tables, and oak benches under large prints. Book rooms of 7 × 6 m (4.2 m high) open off both sides, at least 5 on each side. A room has up to 8 bay places: 2 on each side wall, 4 on the back wall under a high window. A reading table with benches stands in the middle of each room.
- A floor of the hall has at most 15 rooms on each side. A library that needs more than 30 rooms gets more floors; each side of each floor has half of the rooms that the books need on that floor, rounded up, and at least 5. Each floor has the same plan, 4.8 m above the floor below. The sections run on from floor to floor: the ground floor fills first, then the floor above, each from the entrance. 10,000 books fill 9 rooms on one floor; 40,000 books need 31 rooms, so they get two floors of 8 rooms on each side (one floor holds up to about 39,600 generated books); 60,000 books fill 45 rooms on two floors of 12 rooms on each side, in a hall of 101 m.
- The upper floors open onto the hall through galleries of 3.4 m along both sides, in front of the room openings. The middle of the hall is a void up to the ceiling. The galleries have an oak fascia, oak joists under them, and railings of brass balusters with an oak handrail.
- A wide stair at the far end connects the floors: two flights of 2.4 m side by side, with 16 steps of 15 cm in each. Flight A climbs toward the end wall to a landing at half the storey, in front of the tall end window; flight B climbs back to a bridge across the void, which joins the two galleries. A plaster spine and plaster parapets with oak caps enclose the flights. Under the visible steps, ramps carry the player, so that the player walks up and down with the normal movement.
- Each floor has a brass directory at the stair: on the face of the stair (ground floor), or on the wall beside the bridge (upper floors). It lists the rooms of that floor, with their numbers and genres. The directory at the entrance (on the right wall, by the door, also with one floor) lists every floor. The sign of each room starts with its number. A click on a line of a directory glides the user to that room.
- In the hall, each genre is one section. A section takes whole bays, at about 86 % of their shelf length. The sections run on from bay to bay and from room to room, so a room can hold several genres, and a genre can span rooms. A room gets a bay only where books stand: the last room with books can have fewer than 8 bays, and a print takes the place of the missing bays. With 10,000 books, the books fill 70 bays in 9 rooms.
- Inside a section, the books spread evenly over its shelves. The last shelf of a section is about half full: this is the spare space at its end.
- The rooms are in this order: by distance from the entrance, the left room before the right room. Inside a room, the bays are in this order: the left wall from the mouth inward, the back wall from left to right, the right wall from the back outward. Each bay is read from the top shelf down. A small brass label above a bay names the genre that starts there.
- The sign over the opening of a room names its genres. A genre that spans more than one room also shows the author range, for example "Science fiction A–Kh". The range uses two letters where one letter does not tell two rooms apart.
- The rooms that the books do not need are reading rooms: two armchairs, two floor lamps, a side table, a rug, plants, and prints.

### Books

- A book is a box: its height comes from its format (with ±2.5 % random variation), its thickness from its page count (300 pages if the count is missing). Random values come from the book ID, so the scene is the same each time.
- The book shader draws the spine colour, the bands, cloth and leather grain, a rounded hardcover spine, the page block on the top and the fore-edge, and a contact shadow at the bottom.
- The nearest books, up to 328, get their title and author from a 4096 × 4096 atlas of 336 slots (96 × 512 px each). The slots follow the camera. A Web Worker draws each spine on an `OffscreenCanvas` and sends back its pixels. The page uploads them as a small new texture, and the GPU copies it into the atlas. The atlas holds premultiplied sRGB values, with mipmaps. If the browser has no `OffscreenCanvas`, or the worker fails, the page draws the spines itself, for at most 4 ms per frame.
- A spine narrower than 13 mm shows one line with the title and the surname.
- The book being read stands 4 cm forward. Its ribbon hangs in front of the shelf edge. The length below the book is 1.2 cm plus 17 cm times the progress.
- An unread book has a thin paper slip that sticks out 1.2 to 1.8 cm from its top, about 4 cm behind the spine, turned and leaning a little. The slip of a Next up book has the accent colour (`accent=`); the others are off-white papers.
- A book shows wear near the camera: creases on the spines of paperbacks, the joints of hardcovers, rubbed heads and tails, scuffs, and a faded top. The wear fades with distance, so that the fine lines never shimmer. The spine of a hardcover is rounded in its normal, not only in its colour.

### Light

- By default, the light of each scene is baked on the GPU when the scene opens (see "Realism"). The bake replaces the real-time lights, the shadow map, and the baked occlusion of the next points; they stay for `gi=0` and for a page without the assets.
- With `gi=0`, daylight is one directional light with soft shadows. The shadow map is computed once per scene, not each frame.
- The environment light is a cube map of the room itself, rendered once from its middle. The gallery scales it to the brightness of the capture of the 3,000-book gallery: the capture of a short gallery sees more of its sunlit floor and is up to 1.8 times brighter.
- The hall with more than one floor has one floor mesh for each floor, each with its own baked occlusion map.
- Ambient occlusion is baked: vertex colours inside bays, on walls, and on floors, an occlusion factor for each book from its bay, and an occlusion map for each floor from a height map of the room (`src/bake.js`).
- In the hall and the gallery, the furniture, the plants, and the prints merge into one mesh for each material. The labels, the signs, and the directories share a few texture pages (`src/plates.js`). The hall with 10,000 books needs about 45 draw calls, with 60,000 books about 80.
- The wood of each pair of rooms of the hall has two levels of detail: beyond 16 m, the bays have no subdivisions. The books draw after the walls, so that the depth test rejects the books behind a wall before their shader runs.
- All materials compile when a scene opens, and one render of everything without culling uploads every geometry and texture, so that nothing compiles or uploads while the user walks.
- Boxes of the hall are subdivided only along the axes where their baked occlusion changes. Long subdivided boxes and thin boards become tiny triangles at a distance, and tiny triangles cost GPU time: in the 60,000-book hall they cost more than the 60,000 books.

### Movement

- The movement runs in fixed steps of 1/240 s (`src/player.js`). The view interpolates between the last two steps. So the movement is the same at every frame rate, and the view is 4 ms behind the movement.
- The walking speed is 1.5 m/s. With Shift, the running speed is 3.0 m/s. A diagonal walk has the same speed. The velocity follows the keys through a critically damped spring: the acceleration starts at zero, the user reaches 95 % of the speed after 0.2 s, and stops after 0.15 s (below 0.05 m/s, the speed becomes zero). The speed never grows past the speed that the keys ask for, also when the rate of the spring changes (a jump, a landing).
- The left and right arrow keys turn at 120°/s, through a spring: 95 % of the turn rate after 0.17 s.
- The mouse turns the view by exactly 0.0022 radians for each pixel, times the look speed (`look=`). There is no smoothing. The pitch stops at ±85°.
- A jump starts at 3.0 m/s and reaches 0.46 m. It lasts 0.61 s. Space up to 0.12 s before a landing jumps at the landing. In the air, the keys change the velocity slowly (a spring of rate 5/s).
- The player is a circle of 0.28 m radius and 1.8 m height, with the eye at 1.65 m. `src/world.js` has two kinds of solid. A wall (walls, bays, furniture, railings, parapets) blocks the player wherever the two overlap in height. A walkable solid (floors, ramps, the landing, the bridges) carries the player; its side blocks the player only where its top is more than 0.36 m above the feet.
- Each step moves the circle, then pushes it out of the deepest overlap along the contact normal (up to four times), and removes the part of the velocity that goes into the solid. So the user slides along a wall at an angle and around a corner. One step pushes at most 2 cm more than its movement: a player inside a solid walks out of it smoothly.
- The feet stand on the walkable surface under the centre point of the circle. A sample over a circle finds the top of the next solid before the ramp and makes a step at each change of slope. The feet follow a floor down by at most 0.42 m; more is a fall.
- Under the visible steps of the stair, a ramp runs from the floor that the flight leaves to the floor that it reaches, so that the feet have no step at either end. The eye follows the feet through an offset that a critically damped spring (rate 18/s) brings back to zero. So the eye height has no jolt and no bounce. On the stair the eye is up to about 8 cm (walking) or 17 cm (running) below its height over a flat floor; it rises to its height after the stair. A jump and a fall move the eye directly.
- The vertical field of view comes from a horizontal field of view of 75°, between 45° and 62°: 51° in a window of 1440 × 900. The earlier prototype had 62° vertically (82° horizontally), which stretched the edges.
- A glide follows a smooth path at eye height. In the hall, the path goes around the reading table of the current room, leaves the room through its opening, goes along the aisle beside the tables or along the gallery, and enters the target room through its opening, around its reading table. The ground floor is crossed between two tables; an upper floor is crossed over the bridge. A glide to another floor goes by the stair: up flight A, across the landing, up flight B to the bridge (or the other way down). In the gallery, a glide to the other wall crosses the room between two tables. In the nook and the home library, the path goes around the furniture (`src/views.js`, `roomGlidePath`: the shortest way on a grid of 0.1 m cells that keeps the camera 0.2 m from every solid). The end of a path moves out of the solids, so that the player can take over there (in the home library, the foot of the ladder stands in front of some books).
- Long straight parts of a glide get a point every 4 m, so that the curve does not swing wide at a corner. The view turns at most 4 rad/s during a glide: a glide that must turn more takes longer. A glide shorter than 0.6 m only turns to the book.
- A movement key stops a glide. The player takes over with the pose and the velocity of the glide: the feet go to the floor under the eye, the eye stays where it is and settles at its height, and the velocity fades to the speed of the keys.
- The solids of each scene are in `src/solids.js`, apart from the visible parts in the scene files. If a scene moves or resizes a wall or a piece of furniture, change its solid too. `debug=collide` shows them.

## Realism

The prototype aims at an image that reads as a photograph of a real library (`docs/library/3d.md`, "Realism checks"). The heavy work happens when a scene opens: the bake of the light. Each frame then reads the bake and adds a few image passes. Each technique below works the same way in a native Metal renderer: the bake is a compute or fragment pass over a light-map atlas with a BVH, and the frame is a forward pass plus full-screen passes.

### Assets

`tools/fetch-library3d-assets` downloads the assets into `.tools/library3d/`, and `src/assets.js` loads them. All are CC0 from Poly Haven. They are not in git.

- 7 photo textures of 2k (colour, normal, roughness): white maple and ash veneer (the bays), white oak veneer (tables, floors, frames), plaster, linen, wool herringbone, and a wool weave.
- 3 skies: each as an HDR panorama of 1k for the bake and as a tone-mapped photograph of 8k for the window views. Day: `lilienstein` (a strong sun, fields, and hills). Dusk: `pond_bridge_night`. `epping_forest_02` is a spare forest sky.
- 28 models of 1k glTF: armchairs, a side table, plants, pots, vases, bowls, baskets, pillows, spectacles, a magnifying glass, and notepads.

### The bake of the light (`src/gi.js`)

1. While a scene builds, each box of a `BoxBuilder` registers its faces in a light-map atlas (`LM.faces`), the lamps their positions (`addLamp`), and each window opening a portal (`addPortal`). Meshes without a light map (models, chairs, round things) get a light sample at each vertex instead (vertices closer than 2 mm share one, 1.5 cm on meshes of more than 20,000 vertices). Each book gets two samples on its spine, at a quarter and at four fifths of its height.
2. The CPU fills a texel-space G-buffer: the world position and the normal of each texel. The texel is 3.5 cm in the nook and the home library and 5 cm in the gallery and the hall; it grows until the atlas (2048 texels wide) holds every face. A face that 160 rays find hidden on all sides (inside a wall, under a bay) gets no texels.
3. A fragment shader traces paths through a BVH of the whole scene (three-mesh-bvh, `bvhIntersectFirstHit`), books included. For each texel and pass: 4 cosine-weighted rays for the indirect light, 2 samples of the sky through the window portals, a shadow ray to a point of the sun disk, and a shadow ray to one lamp, chosen by its unshadowed contribution. A lamp under a shade lights only downward (a cosine lobe). The ray directions follow a low-discrepancy sequence (R2) with a fixed random shift for each texel, which removes much of the noise for the same number of rays.
4. Three phases (6, 10, and 40 passes) give three bounces: a ray that hits a surface reads the irradiance of the phase before at that point. The direct and the indirect light accumulate in two float targets.
5. A denoiser blurs each face of the atlas separately: a separable Gaussian that walks out from each texel and stops at the edge of its face and at texels inside a solid. The indirect light gets a wide blur, the direct light a narrow one that keeps the edges of sun patches.
6. The result goes into IndexedDB under the scene, the book count, the scheme, the sky turn, the sun, and a fingerprint of the geometry. The next visit reads it back in about 2 s. Bake times on this Mac (Apple M5, headless Chrome, by day): nook 2 s, home library 8 s, gallery with 3,000 books 12 s, hall with 10,000 books 37 s (54 s at dusk, with 48 lamps), hall with 60,000 books 92 s. The 60,000-book hall needs texels of 19.5 cm to fit the atlas: its light is soft and has no small detail.
7. Brightness that comes in through a window and lands in a closed area does not leak: the denoiser stops at solids, each portal sits 1 cm outside its glass, and very bright single rays (fireflies) are clamped.

### Materials and objects

- The materials keep their three.js lighting for the direct specular, and the bake replaces the diffuse light of the environment (`src/look.js`, `giMaterial`). The specular light of the environment is dimmed where the bake is dark, so that the inside of a bay does not shine.
- The bays are light white oak (the photo veneer with a pale tint): the maple veneer read as a flat colour from across a room. The spines of hardcovers are rounded in their normal.
- Box edges get a rounded normal over the last 3 mm (`BEVEL`), so that boards catch a thin highlight on their edges. Far away, the rounding widens to a pixel and fades, so that it does not flicker.
- Each board of a `BoxBuilder` gets its own placement of the veneer and its own tone, from a hash of its corners. The floor is drawn as planks of 15 cm with joints of random length in each row: each plank has its own part of the veneer (rows alternate between two halves of the range; planks of a row step by the golden ratio, so that no two neighbours match), its own tone, and its own sheen, and a fine groove.
- Plaster and fabric textures multiply the colour of their material (`TINT_MAP`), so that one texture serves many colours.
- Objects come from models (`src/props.js`). A `PropPicker` gives each place its model from a shuffled list, a random turn, and a size within ±10 %. The reading chairs take one of 12 turns and one of 4 sizes each. `PROPS.list` logs every object for the checks.
- Contact shadows (`src/contact.js`): a soft dark rectangle on the surface at the base of each object and each box that stands on a floor. Objects with legs get a spot at each foot and a faint shade under the whole. Walls get a wide, light shadow at their foot. All rectangles are one mesh and one draw call.
- Details: painted skirting boards, panel radiators under the windows, sockets and switches, recessed ceiling lights, a smoke detector (`src/details.js`).

### The image (`src/look.js`)

1. The scene renders into a multisampled half-float target (4 samples) with a depth texture. The materials write the light through a reversible compression (`c / (1 + max(c))`), so that the multisample resolve does not let very bright pixels dominate their edges.
2. Screen-space occlusion at half size: 16 taps in a disk of 35 cm, turned by a 4 × 4 pattern, and a blur that respects depth. It reads exact depth texels: a lookup between texels makes stripes on walls seen at a grazing angle.
3. Depth of field of a 35 mm camera at f/5.6, focused on the nearest of three depths in the middle of the image: 12 taps in a disk of up to 5 pixels, from the linear depth of the occlusion image. A sharp thing in front does not spread into the blur behind it. `dof=0` turns it off.
4. Bloom from a quarter size, in 4 levels.
5. AgX tone mapping, with a little more contrast (1.14) and colour (1.12), white balance, a soft vignette, a fixed grain, and dither.
6. The windows: the glass is a dark, glossy material that reflects the room, and its emission is the 8k photograph of the sky, looked up by the direction from the camera through the glass (the view is far away). The photograph turns with the panorama of the bake, so that the sun patches agree with the view.

### Schemes

- Light (default): the day sky, the sun, the lamps off. The exposure follows the 60th percentile of the baked light.
- Dark (`scheme=dark`): dusk. The sky panorama at 5 % with a blue tint, no sun, the lamps lit, and a second bake. Pendants, table lamps, and ceiling lights light downward; floor lamps light all around. The galleries of a hall with more than one floor get ceiling lights under each gallery and pendants over the top gallery, every 8 m. The exposure follows the 90th percentile of the baked light: the pools of the lamps stay readable and the rest of the room falls dark. The window glass also shows a little blue haze over the dark trees. The brass stays brass; the accent colour (`accent=`) colours only the slips of Next up books.

### Realism checks

The checks (`docs/library/3d.md`, "Realism checks", "The light", and "Smoothness") are of two kinds.

**Scores.** `ryn-realism` (`tools/realism`) scores screenshots against `tools/realism/rubric.md` with a vision model: 8 parts from 1 to 10. `realism/views.json` lists the fixed views: 18 views of all tiers, with generated books, in the Light and the Dark scheme.

```bash
node prototypes/library-3d/realism.mjs shoot both          # 36 screenshots into .design-cache/library-3d/realism/shots/
cargo run -q --release -p ryn-realism -- score .design-cache/library-3d/realism/scores.json .design-cache/library-3d/realism/shots/*.png
cargo run -q --release -p ryn-realism -- check .design-cache/library-3d/realism/scores.json prototypes/library-3d/realism/scores.json
```

`REALISM_RUNS=1` scores each shot once (quick); the record uses 3 runs (the median). `realism/scores.json` is the recorded baseline: `check` fails if a part scores below 8 or more than 1 below the baseline. The screenshots stay in `.design-cache/`, never in git.

**Automatic checks.** `node prototypes/library-3d/realism.mjs check` (about 15 minutes) opens each fixed view in headless Chrome with the GPU, runs `src/realism.js` in the page, and writes `.design-cache/library-3d/realism/checks.json`. It exits with 1 if a check fails. A name as the last argument keeps only the views that contain it.

- Repeats: no view shows two objects of one model with the same turn (within 2°) and size (within 1.5 %). The visible objects come from a render with one flat colour for each object (an object counts from 60 pixels in 480 × 300). The check runs on each fixed view and on a view every quarter second of a recorded run in each tier (`tour`, `gallery-aisles`, `upper-floor`).
- Floating objects: from five points of the bottom of each object, a ray down finds a surface within 1 cm. In the image, the base of each visible object is darker than a ring a little farther out (at least 1.5 % darker, for at least 75 % of the objects of a view); the samples count only where the depth image shows the surface.
- Texture placement: no two touching boards of one `BoxBuilder` share a placement of the texture, no two neighbouring floor planks (by the rule of the plank shader, for 120 rows), and no two neighbouring books on a shelf look the same (colour, bands, material, spine texture, and wear seed).
- Windows: in each view with a window, by day and at dusk, the view through the glass has detail: 2.5 % or more of its pixels lie on an edge (a gradient over 5 % of the brightness plus 20 steps of 8 bits). Measured on five views: a window of one flat colour, pale or dark, 0.2 to 1.7 %; the views by day 3.2 % (a clerestory that shows only sky) to 17 %, at dusk 16 to 22 %.
- Shimmer: the camera turns by about a fifth of a pixel a frame for 12 frames. At the edges of the image, the mean second difference of each pixel over time must be at most 10 (8-bit steps) and its 99th percentile at most 120. Measured in the gallery of the 60,000-book hall: 8.9 and 66 with 4 × MSAA, 18.4 and 162 without (`msaa=0`).

## Checks of the movement

`node prototypes/library-3d/movement.mjs` checks the movement in Node, without a browser (about 40 s). It builds the plan and the solids of each tier with generated books: the nook with 22 and 200 books, the home library with 600 and 1,200, the gallery with 1,201, 3,000, and 5,000, and the hall with 10,000 and 60,000 (two floors). It has four parts. `node prototypes/library-3d/movement.mjs sweep` runs one part, `--scene=hall:60000` runs one scene, and `--quick` makes fewer walks.

- `speed`: the walking and the running speed, the time to full speed, the time to stop, the slide after the key comes up, the acceleration of the first frame, the turn rate, the jump, and the mouse, at 60 Hz and at 120 Hz frames. The same walk at 60 Hz and at 120 Hz must give the same camera positions.
- `sweep`: from every reachable place near every wall, bay, piece of furniture, railing, parapet, stair, landing, and bridge, the player walks, runs, and strafes into it from 7 angles (-70° to 70°), on each floor and on the landings. In the hall, walks aimed at each doorway, at 5 angles, must go through it. A flood fill from the anchors finds the reachable places.
- `traces`: the play sessions of `traces/*.json`, at 60 Hz and at 120 Hz. Each walk from a standstill on open ground must reach 95 % of its speed within 0.22 s, and each stop must take at most 0.19 s.
- `fuzz`: 6 random walks of 60 s in each scene, with random keys, turns, and jumps, at 60 Hz, at 120 Hz, and with frame times that vary by 8 %.

`src/trace.js` (`checkFrames`) checks every frame of a walk, a play session, or a recorded run:

- The player is never inside a solid (by more than 1 mm), and the feet are never inside a floor or below the ground floor.
- The player never stops for more than 0.1 s while a movement key is held, the player is on the ground, and the way is open (no solid 5 cm ahead in the wanted direction).
- No fall: the player is never in the air longer than a jump.
- No sudden jump of the camera position: in one frame, the camera moves at most as far as the running speed allows (or the speed of a glide, which fades after a movement key stops the glide), and at most 4.8 m/s up or down (a jump from a stair).
- No sudden turn: in one frame, the view turns at most as much as the mouse and the turning keys turn it (4 rad/s during a glide).
- The eye height changes smoothly: on the ground, the vertical acceleration of the eye is at most 12 m/s², and the eye never goes more than 2 mm past the floor heights of the last half second (a bounce).
- A glide keeps the camera 0.15 m from every solid.

To see the frames of a play session: `node prototypes/library-3d/movement.mjs none --dump=stairs,hall:60000,60,5,8` (trace, scene, frame rate, from, to). `--dump=fuzz:60001,hall:60000,0,26,27` shows a random walk.

A trace is a JSON file in `traces/`. `src/trace.js` describes its actions: press and release keys, wait, turn with the mouse, face a place, walk to a place while the mouse steers, jump, glide to a book or to a room, search, take a book out, and put it back. The places are anchors of each scene (`anchors` in `src/trace.js`). Each defect that a check finds becomes a trace or a check, so that it cannot come back.

### Recorded runs in the browser

`run=tour` plays `traces/tour.json` in real time: it walks, runs, turns fast, jumps, glides to far books, takes books out, searches, stops a glide, and glides to a room. It measures the time between animation frames and checks the movement of every frame. A run fails if one frame misses the display refresh (a frame longer than 1.5 times the median frame), or if a movement check fails. `window.__run` holds the result.

1. Start the server: `prototypes/library-3d/serve 8761`.
2. Run each tier and each floor of the hall in headless Chrome with the GPU, in a session of its own:
   ```bash
   export CHROME_DEVTOOLS_AXI_SESSION=movement
   export CHROME_DEVTOOLS_AXI_CHROME_ARGS="--enable-gpu --ignore-gpu-blocklist --use-angle=metal --window-size=1440,987"
   chrome-devtools-axi open "http://localhost:8761/prototypes/library-3d/?scene=hall&books=60000&dpr=1.5&start=gallery1"
   chrome-devtools-axi perf-start --no-reload --no-auto-stop
   chrome-devtools-axi eval "(() => { window.__app.startRun('tour', { delay: 500 }); return 1 })()"
   # Wait until window.__run is set, then:
   chrome-devtools-axi perf-stop --file /tmp/hall-60000-gallery1.trace.json.gz
   chrome-devtools-axi eval "JSON.stringify(window.__run)"
   node prototypes/library-3d/frames.mjs /tmp/hall-60000-gallery1.trace.json.gz
   ```
   The configurations: `scene=nook&books=22`, `scene=nook&books=200`, `scene=home&books=600`, `scene=home&books=1200`, `scene=gallery&books=1201`, `3000`, and `5000`, `scene=hall&books=10000`, `scene=hall&books=60000` (ground floor), and `scene=hall&books=60000&start=gallery1` (first floor).
3. `frames.mjs` counts the frames of the compositor between the marks `run-start` and `run-end`: presented, dropped, and the frames that came later than 1.5 times the median frame.

Other headless Chrome pages that render WebGL share the GPU, and the DevTools trace adds work. Run each configuration also without the trace, and run a noisy result again.

## Known traps

- A walkable solid that the feet find with a circle (not a point) makes a step where a ramp meets a flat floor: the circle finds the flat top before the ramp. The feet stand on the point under the centre.
- A ramp that starts half a step above the floor makes a step of 7.5 cm at its foot, and the eye jolts (24 m/s² with a spring of rate 18/s). The ramps run from floor to floor.
- A critically damped spring overshoots when its rate changes while it accelerates. At a jump, the speed reached 4.1 m/s in the air. The speed never grows past the wanted speed.
- A landing and a new jump can fall in one frame (two steps of 1/240 s in a frame of 1/120 s). A check of the time in the air counts the landings.
- `chrome-devtools-axi eval` of a promise that lasts as long as a run times out. Start the run in a function that returns at once, and poll `window.__run`.

- Headless Chrome with `--screenshot` and `--virtual-time-budget` captures glides partway, and sometimes before the page has loaded. Use a DevTools session (`chrome-devtools-axi`) and wait for `window.__ready`.
- A WebGL upload from a 2D canvas into a large texture that queued frames still read makes the CPU wait, up to hundreds of milliseconds. The atlas avoids it: the GPU copies each new spine into a render target.
- The first draw of text in a font face takes several milliseconds. The page and the worker draw each face once at load. The worker must load the fonts from the stylesheet link of Google Fonts (`rel="stylesheet"`), not from the `preconnect` link: that link has no CORS headers.
- With `--disable-frame-rate-limit`, the CPU runs far ahead of the GPU, and any GL call can wait for the queue. Frame-time spikes in that mode do not show with the normal frame clock. Measure smoothness with the normal frame clock.
- Two boxes whose faces lie in one plane flicker in blocky patches (z-fighting). Build the walls so that no two faces of plaster or wood lie in one plane, for example a door frame inside the opening, not on the face of the wall.
- `python3 -m http.server` resets some of the ~20 parallel module requests (its listen backlog is 5), and the browser caches modules. Use `serve`.
- The camera's far plane must reach the end of the hall: with 60,000 books the hall is 101 m long. The page sets it from the scene.
- Other headless Chrome pages that render WebGL share the GPU. Close them before you measure frame times, and compare with the 10,000-book hall in the same conditions.
- In headless Chrome, the device pixel ratio is 1, so the default pixel ratio of the page is 1. Pass `dpr=1.5` to measure as `REPORT.md` does.
- three.js sorts opaque meshes by material before distance. A large merged mesh that hides others does not draw first because it is near; set `renderOrder` where the order matters.
