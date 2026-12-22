//! The render scene of a layout (`docs/library/3d.md`, "Scene assembly"): the architecture
//! with its details (skirting, window frames and reveals, doors, beams, stairs, railings),
//! the bays, the furniture, the objects, the brass plates, the lamps, the contact shadows,
//! the view out of the windows, the sun, and the lamps of the dusk.
//!
//! The places and the sizes come from the layout. This module chooses the look: the photo
//! materials and the models of the assets (`assets.rs`), each board with its own part of the
//! wood texture and its own tone, rounded edges, and models that vary in model, turn, and
//! size. Without the assets it uses plain materials and simple shapes.

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use ryn_library3d::layout::{
    self, BAY_DEPTH, BAY_WIDTH, BOARD, Bay, FurnitureKind, LampKind, ObjectKind, PLINTH,
    Part as Arch, SIDE, Seats, Spot,
};
use ryn_library3d::movement::Vec3 as V64;
use ryn_render3d::math::Vec3;
use ryn_render3d::{
    BookInstance, Environment, Lamp, LampKind as RenderLampKind, Material, Mesh, MeshLighting,
    Planks, ReflectionProbe, Scene, Sky, Sun, SunShadow, Texture, ViewPanorama,
};

use crate::Light;
use crate::art;
use crate::assets::{self, Kind, Textures};
use crate::geometry::{
    self, Frame, Meshes, Uv, aabb, disc, hash, lathe, oriented_box, quad, seed_of, transformed,
};
use crate::gltf;

mod architecture;
mod bays;
mod decals;
mod dress;
mod furniture;
mod plants;
mod prints;
mod rooms;
mod structure;
mod things;

pub use things::{Rest, Thing, Traced, traced};

use dress::leg_frame as dress_leg_frame;

/// A thing that the builder placed: a model of the assets or a design of its own (a chair,
/// a lamp), where it stands, its turn about +y, and its size as a factor of the model. One
/// view must never show the same thing twice with the same turn and size
/// (`docs/library/3d.md`, "Materials and models").
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub name: String,
    pub at: [f32; 3],
    pub yaw: f32,
    pub scale: f32,
}

pub fn placements(l: &layout::Library3d, light: Light) -> Vec<Placed> {
    build(l, Vec::new(), light, false).placed
}

/// The texels per metre of the light map of each kind of surface. The bays carry the contact
/// shadows of the books on their shelves: they get the finest map. The large walls,
/// ceilings, and floors get the coarsest: the light on them changes slowly.
pub const DENSITY_BAYS: f32 = 24.0;
pub const DENSITY_ROOM: f32 = 10.0;

/// The texels per metre of the walls, the floors, and the ceilings of a layout whose rooms
/// cover `area` square metres: fine in a small room (the edges of the sun patches), down to
/// [`DENSITY_ROOM`] in the grand hall, so that the light map stays in its budget.
pub fn room_density(area: f32) -> f32 {
    (28.0 * (80.0 / area.max(1.0)).sqrt()).clamp(DENSITY_ROOM, 28.0)
}
/// The texels per metre of the furniture made of boards: 16. A reading table has no contact
/// patch under its top, only at its legs: the light map holds the shade of the top, and a
/// patch over the whole top took the floor under it to black.
pub const DENSITY_FURNITURE: f32 = 16.0;
/// The texels per metre of a rug: the shadow of a chair on it from a lamp at dusk was a
/// blotch of texels of 6 cm.
pub const DENSITY_RUG: f32 = 40.0;
/// The texels per metre of the objects on the shelves: 48. With 20, the light of a small
/// thing was a smudge without the shade of its own parts. They get a light map, because an
/// object in a bay that the irradiance probes light takes the light of the probes around
/// the bay, which see the room, and glows.
pub const DENSITY_OBJECTS: f32 = 48.0;

/// The texels per metre of the objects on the shelves of a layout whose rooms cover `area`
/// square metres: [`DENSITY_OBJECTS`], less in a hall, whose light map has no room for them.
pub fn object_density(area: f32) -> f32 {
    (DENSITY_OBJECTS * (400.0 / area.max(1.0)).sqrt()).clamp(20.0, DENSITY_OBJECTS)
}

/// The tint that turns the oak into a walnut: the frames of oil paintings and maps, the legs
/// of a sofa, some mouldings. A tint of the oak, not a material of its own, so that it adds no
/// draw.
const WALNUT: [f32; 3] = [0.43, 0.36, 0.31];

/// The bevel of wood and painted edges, in metres.
const BEVEL: f32 = 0.004;

/// How far the face of a plinth (of a bay or of a card catalogue) stands behind the front
/// of the sides: 1.5 cm. The plinth of a bay is birch. It closes the base from the floor up
/// to the lowest shelf (8 cm, `ryn_library3d::layout::PLINTH`), across the width between
/// the side panels. `crates/ryn-scene3d/tests/bases.rs` checks each piece in a library of
/// each tier.
pub(crate) const PLINTH_RECESS: f32 = 0.015;

/// The cloths of the plain books on the shelves (`Builder::cover`).
const COVERS: usize = 10;

/// The colour of every lamp: a warm white. The lamps make pools of light ([`render_lamps`]
/// gives the intensity and the cone of each kind of lamp).
const LAMP_COLOR: [f32; 3] = [1.0, 0.74, 0.47];

/// How far (radians) the view out of a window at dusk looks above the direction from the
/// camera: over the trees to the sky. A window that shows only the dark trees at dusk reads
/// as a noisy dark texture.
const DUSK_VIEW_LIFT: f32 = 0.35;

/// The largest luminance of the view out of a window at dusk at the exposure of the frame
/// (`ryn_render3d::Material::view_pull`).
const DUSK_VIEW_PULL: f32 = 0.19;
/// The same by day: the sky is bright, and the trees keep their greens.
const DAY_VIEW_PULL: f32 = 1.9;

/// The largest luminance of what glows at dusk, at the exposure of the frame
/// (`ryn_render3d::Material::glow_pull`): of the bulbs and the opal under a shade, of a linen
/// shade, and of an opal globe. Without a pull, the metering of a dark room burnt each of them
/// out to a flat white disc.
const BULB_PULL: f32 = 9.6;
const SHADE_PULL: f32 = 3.5;
const OPAL_PULL: f32 = 3.2;

/// The light that a linen shade gives in the bake, as a share of the glow of a bulb.
const SHADE_LIGHT: f32 = 1.5;

/// The glow of a lit linen shade, as a share of the glow of a bulb: 0.08. The shade of a
/// floor lamp glows, and in the bake it lights the wall beside it.
const SHADE_GLOW: f32 = 0.08;

/// A brass bar light (`Builder::bar_light`), in the frame of the surface that holds it:
/// half its length, the height of the bar, the plane of the surface (z), how far the bar
/// stands out of it, how far its light turns back toward the surface (per unit down), its
/// intensity, and the inner and the outer angle of its cone.
struct BarLight {
    half: f32,
    up: f32,
    wall: f32,
    out: f32,
    back: f32,
    intensity: f32,
    cone: (f32, f32),
    /// The spots along the bar: a long shelf light is three, so that the books right under
    /// its middle do not burn out in one hot spot.
    spots: u32,
}

fn v(p: V64) -> Vec3 {
    Vec3::new(p.x as f32, p.y as f32, p.z as f32)
}

fn f3(p: V64) -> [f32; 3] {
    [p.x as f32, p.y as f32, p.z as f32]
}

struct Mats {
    list: Vec<Material>,
    names: Vec<String>,
    by_name: HashMap<String, usize>,
}

impl Mats {
    fn add(&mut self, name: &str, m: Material) -> usize {
        if let Some(&i) = self.by_name.get(name) {
            return i;
        }
        self.list.push(m);
        self.names.push(name.to_string());
        self.by_name.insert(name.to_string(), self.list.len() - 1);
        self.list.len() - 1
    }
}

#[derive(Clone, Copy)]
struct Common {
    plaster: usize,
    paint: usize,
    birch: usize,
    oak: usize,
    /// The oak of thin turned parts (legs, spindles) and the paint of small things (a
    /// switch): they take the probes, as a light map has too few texels across them.
    oak_turned: usize,
    paint_small: usize,
    floor: usize,
    /// The floors of other rooms: planks of other veneers (`floor` is the first).
    floors: [usize; 3],
    brass: usize,
    brass_satin: usize,
    steel: usize,
    black: usize,
    linen: usize,
    wool: [usize; 3],
    fabric: usize,
    bulb: usize,
    shade: usize,
    glow: usize,
    ceramic: usize,
    soil: usize,
    leaf: usize,
    print: usize,
    paper: usize,
    /// The paper things: the notices of the notice boards and the covers of the magazines
    /// (`rooms::goods_texture`).
    goods: usize,
    decal: usize,
    /// One material for the covers of all the books that are things (rows, stacks, open
    /// books) and the canopies of umbrellas: each takes the colour of a cover as its tint, so
    /// that the many small things of a room are one draw (`Builder::cover`).
    cloth: usize,
}

struct Contact {
    centre: Vec3,
    half: [f32; 2],
    yaw: f32,
    margin: f32,
    strength: f32,
}

/// The choice of models for the objects: each kind cycles through its models in a shuffled
/// order, with a turn and a size of their own, so that one view never shows the same model
/// with the same turn and size twice.
struct Picker {
    queues: HashMap<&'static str, Vec<usize>>,
    counts: HashMap<&'static str, u32>,
    seed: u32,
}

impl Picker {
    fn next(&mut self, kind: &'static str, n: usize) -> usize {
        let seed = self.seed;
        let count = self.counts.entry(kind).or_insert(0);
        *count += 1;
        let c = *count;
        let q = self.queues.entry(kind).or_default();
        if q.is_empty() {
            let mut list: Vec<usize> = (0..n).collect();
            for i in (1..n).rev() {
                let j = (hash(seed ^ c, i as u32) * (i + 1) as f32) as usize;
                list.swap(i, j.min(i));
            }
            *q = list;
        }
        q.pop().unwrap_or(0)
    }

    /// The `n`-th turn and size of a kind: 12 turns 30° apart in a jumping order, and 4
    /// sizes 3 % apart, so that 48 objects of a kind come before a pair repeats.
    fn variation(&mut self, kind: &'static str) -> (f32, f32) {
        let c = self.counts.get(kind).copied().unwrap_or(0);
        let turn = ((c * 5) % 12) as f32 / 12.0 * TAU + hash(self.seed, c) * 0.2;
        let scale = 0.955 + ((c / 12) % 4) as f32 * 0.03;
        (turn, scale)
    }

    /// The next variant of `kind`: a step of turn from -6 to 6 and a size from 0.964 to
    /// 1.036. The pairs of 91 things of a kind in a row are all different, so that one view
    /// never shows the same thing twice with the same turn and size. Without the models
    /// (plain materials), a thing of a model is drawn as a design of the builder, and it
    /// takes its pair from the count of that design. `crates/ryn-scene3d/tests/dressing_plain.rs`
    /// checks this mode (`assets::use_folder(None)`), and `tests/dressing.rs` the mode of the
    /// machine.
    fn variant(&mut self, kind: &'static str) -> (f32, f32) {
        let count = self.counts.entry(kind).or_insert(0);
        let c = *count;
        *count += 1;
        let turn = ((c * 3) % 13) as f32 - 6.0;
        let size = 1.0 + ((c % 7) as f32 - 3.0) * 0.012;
        (turn, size)
    }
}

struct Builder<'a> {
    l: &'a layout::Library3d,
    light: Light,
    photo: bool,
    tex: Textures,
    mats: Mats,
    c: Common,
    meshes: Meshes,
    contacts: Vec<Contact>,
    /// Soft shadows on walls, behind things that hang there: `yaw` is the facing of the wall.
    wall_contacts: Vec<Contact>,
    /// The lamps that the builder adds to those of the layout (the picture lights, the
    /// pendants of the hall): lit at dusk.
    extra_lamps: Vec<Lamp>,
    picker: Picker,
    /// The artworks of the atlas, the slot of each print of the layout (in the order of the
    /// objects), and the number of prints built so far.
    arts: Vec<art::Artwork>,
    art_slots: Vec<usize>,
    art_next: u32,
    glass: HashMap<i32, usize>,
    models: HashMap<(String, usize), usize>,
    room_density: f32,
    /// The density of the objects on the shelves ([`object_density`]).
    object_density: f32,
    /// The boxes that hide the faces against them (`Meshes::drop_covered`).
    solids: geometry::Solids,
    floor_plants: usize,
    /// The rugs: the frame of each (its centre on the floor, turned by its facing) and its
    /// half size. A contact shadow on a rug lies on its top.
    rugs: Vec<(Frame, [f32; 2])>,
    placed: Vec<Placed>,
    lamp_designs: HashMap<u32, u32>,
    books: Vec<BookInstance>,
    trace: Option<things::Trace>,
    /// The boards of wood so far, by material and cell of 0.5 m: the box of each and the
    /// offset of its texture (see [`Builder::board_offset`]).
    boards: HashMap<(usize, [i32; 3]), Vec<Board>>,
}

type Board = ([f32; 3], [f32; 3], [f32; 2]);

/// The darkness of the halo around the contact shadow of a larger thing, as a share of the
/// darkness of its contact shadow.
const HALO: f32 = 0.45;
/// The darkness of the patches around the things on a wall, as a share of their strength: at
/// 1 they read as dark halos around the frames.
const WALL_CONTACT: f32 = 0.6;
/// The darkness of the contact shadow under a thing on a floor or a board, as a share of its
/// strength.
const CONTACT: f32 = 1.25;

const RUG: f32 = 0.01;

/// The scene of a layout in a light.
///
/// - Daylight has the sun of the layout with its shadow map over its target, and a sky
///   gradient for the bake.
/// - Dusk has no sun and a faint dark blue sky, because the lamps light the rooms, not the
///   sky. The bulbs are lit. Besides each lamp of the layout, the builder adds a picture
///   light over each print on a wall, a brass shelf light over each bay (a bar on the front
///   of the top board, with three spots along it), and pendants (`added_pendants`).
///   Without the shelf light, a near view of a bay of the gallery library or the grand
///   hall at dusk is too dark to read.
/// - The bake lights the rooms with all lamps (`dusk_lamps`). A pendant, a table lamp, and
///   a shelf light are spots down; a floor lamp also sends a faint wide wash up through the
///   open top of its shade.
pub fn scene(l: &layout::Library3d, books: Vec<BookInstance>, light: Light) -> Scene {
    scene_with_names(l, books, light).0
}

pub fn scene_with_names(
    l: &layout::Library3d,
    books: Vec<BookInstance>,
    light: Light,
) -> (Scene, Vec<String>) {
    build(l, books, light, false).finish()
}

fn build(
    l: &layout::Library3d,
    books: Vec<BookInstance>,
    light: Light,
    trace: bool,
) -> Builder<'_> {
    let photo = assets::root().is_some();
    let mut tex = Textures::default();
    let mut mats = Mats {
        list: Vec::new(),
        names: Vec::new(),
        by_name: HashMap::new(),
    };
    let prints: Vec<([f32; 3], bool)> = l
        .objects
        .iter()
        .filter(|o| o.kind == ObjectKind::Print)
        .map(|o| (f3(o.position), o.size.x > o.size.y))
        .collect();
    let (arts, art_slots) = art::assign(&prints);
    let c = common(&mut mats, &mut tex, light, photo, &arts);
    let area = (l.architecture.rooms.iter())
        .map(|r| ((r.max.x - r.min.x) * (r.max.z - r.min.z)) as f32)
        .sum();
    let mut b = Builder {
        l,
        light,
        photo,
        tex,
        mats,
        c,
        meshes: Meshes::default(),
        contacts: Vec::new(),
        wall_contacts: Vec::new(),
        extra_lamps: Vec::new(),
        picker: Picker {
            queues: HashMap::new(),
            counts: HashMap::new(),
            seed: 0x5eed,
        },
        arts,
        art_slots,
        art_next: 0,
        glass: HashMap::new(),
        models: HashMap::new(),
        rugs: Vec::new(),
        placed: Vec::new(),
        lamp_designs: HashMap::new(),
        books,
        trace: trace.then(things::Trace::default),
        boards: HashMap::new(),
        floor_plants: l
            .objects
            .iter()
            .filter(|o| o.kind == ObjectKind::Plant && matches!(o.spot, Spot::Floor))
            .count(),
        room_density: room_density(area),
        object_density: object_density(area),
        solids: geometry::Solids::default(),
    };
    b.architecture();
    b.windows();
    b.doors();
    b.flights();
    b.railings();
    b.stair_details();
    b.gallery_details();
    b.doorways();
    b.wainscot();
    for f in &l.architecture.furniture {
        let rest = match f.kind {
            FurnitureKind::NoticeBoard | FurnitureKind::Rail => Rest::Hangs,
            _ => Rest::Stands,
        };
        b.thing(&format!("{:?}", f.kind), Some(rest), |b| b.furniture(f));
    }
    for bay in &l.bays {
        b.thing("bay", Some(Rest::Stands), |b| b.bay(bay));
    }
    for o in &l.objects {
        let rest = if o.kind == ObjectKind::Print {
            Rest::Hangs
        } else {
            Rest::Stands
        };
        b.thing(&format!("{:?}", o.kind), Some(rest), |b| b.object(o));
    }
    for e in &l.bookends {
        b.thing("bookend", Some(Rest::Stands), |b| {
            b.bookend(v(e.position), e.facing as f32, e.height as f32)
        });
    }
    b.plates();
    b.thing("wall dressing", Some(Rest::Hangs), |b| b.wall_dressing());
    for lamp in &l.architecture.lamps {
        b.thing("lamp", Some(Rest::Hangs), |b| b.lamp(lamp));
    }
    for lamp in added_pendants(l) {
        b.lamp(&lamp);
        b.extra_lamps.extend(
            render_lamps(&lamp)
                .into_iter()
                .map(|l| Lamp { range: 10.0, ..l }),
        );
    }
    b.corner_decals();
    b.wall_marks();
    b.floor_wear();
    b.traffic_wear();
    b.contact_decals();
    b
}

fn common(
    m: &mut Mats,
    tex: &mut Textures,
    light: Light,
    photo: bool,
    arts: &[art::Artwork],
) -> Common {
    let dusk = light == Light::Dusk;
    let plain = |base: [f32; 3], roughness: f32| Material {
        base_color: base,
        roughness,
        ..Material::default()
    };
    let wood = |tex: &mut Textures, tint: [f32; 3], roughness: f32, normal: f32| -> Material {
        if !photo {
            return Material {
                base_color: [tint[0] * 0.52, tint[1] * 0.42, tint[2] * 0.30],
                roughness,
                bevel: BEVEL,
                ..Material::default()
            };
        }
        let d = "textures/white_oak_veneer/white_oak_veneer";
        Material {
            base_color: tint,
            base_color_texture: Some(tex.file(format!("{d}_diff_2k.jpg"), Kind::Color, 2048)),
            normal_texture: Some(tex.file(format!("{d}_nor_gl_2k.jpg"), Kind::Linear, 1024)),
            normal_scale: normal,
            orm_texture: Some(tex.file(format!("{d}_rough_2k.jpg"), Kind::Roughness, 1024)),
            roughness,
            bevel: BEVEL,
            variation: 0.1,
            ..Material::default()
        }
    };
    let cloth = |tex: &mut Textures, name: &str, color: [f32; 3], strength: u8, normal: f32| {
        if !photo {
            return plain(color, 0.95);
        }
        let d = format!("textures/{name}/{name}");
        Material {
            base_color: color.map(|c| c * 2.0),
            base_color_texture: Some(tex.file(
                format!("{d}_diff_2k.jpg"),
                Kind::Detail { strength },
                1024,
            )),
            normal_texture: Some(tex.file(format!("{d}_nor_gl_2k.jpg"), Kind::Linear, 1024)),
            normal_scale: normal,
            roughness: 0.95,
            ..Material::default()
        }
    };
    let plaster = if photo {
        let d = "textures/plastered_wall_04/plastered_wall_04";
        Material {
            base_color: [0.76 * 2.0, 0.75 * 2.0, 0.72 * 2.0],
            base_color_texture: Some(tex.file(
                format!("{d}_diff_2k.jpg"),
                Kind::Detail { strength: 80 },
                1024,
            )),
            normal_texture: Some(tex.file(format!("{d}_nor_gl_2k.jpg"), Kind::Linear, 1024)),
            normal_scale: 0.85,
            roughness: 0.93,
            bevel: 0.006,
            // Painted plaster: a little lighter and darker over metres. With 0.12 the walls
            // read as blotched.
            variation: 0.04,
            ..Material::default()
        }
    } else {
        plain([0.80, 0.78, 0.74], 0.95)
    };
    let brass = |tex: &mut Textures, roughness: f32| Material {
        // An old brass, a little darker and more golden than new metal: paler, it read as
        // a pale card at dusk.
        base_color: [0.66, 0.49, 0.27],
        metalness: 1.0,
        roughness,
        orm_texture: photo.then(|| {
            tex.file(
                "textures/plastered_wall_04/plastered_wall_04_rough_2k.jpg",
                Kind::MetalRoughness,
                512,
            )
        }),
        bevel: 0.001,
        ..Material::default()
    };
    // A floor of planks of the veneer `first` and of the veneers `more`, side by side in one
    // image (`Kind::Strips`): each plank takes its wood from one of them, so that a large floor
    // shows the figure of several photos. The white oak is photographed with its grain up the
    // image; the others across it, turned so that it runs along the planks. The tint gives
    // the tone of the floor.
    let planked = |tex: &mut Textures, first: &str, more: &[&str], tint: [f32; 3]| -> Material {
        let base = Material {
            planks: Some(Planks {
                width: 0.16,
                min_length: 0.9,
                max_length: 2.2,
                texture_size: 2.0,
                tone: 0.10,
            }),
            bevel: 0.0,
            // Wear and oil over the floor: paths, patches, and a sheen that varies.
            variation: 0.2,
            ..wood(tex, tint, 0.5, 0.3)
        };
        if !photo {
            return base;
        }
        let file = |name: &str, suffix: &str| format!("textures/{name}/{name}_{suffix}");
        let upright = |name: &str, k: Kind| {
            if name == "white_oak_veneer" {
                k
            } else {
                Kind::Turned(Box::new(k))
            }
        };
        let root = assets::root().unwrap_or_default();
        let mut strips = |suffix: &str, k: Kind, max: u32| {
            let more: Vec<(std::path::PathBuf, Kind)> = more
                .iter()
                .map(|n| (root.join(file(n, suffix)), upright(n, k.clone())))
                .collect();
            let kind = Kind::Strips {
                inner: Box::new(upright(first, k)),
                more,
            };
            tex.file(file(first, suffix), kind, max)
        };
        Material {
            base_color: tint,
            base_color_texture: Some(strips("diff_2k.jpg", Kind::Color, 2048)),
            normal_texture: Some(strips("nor_gl_2k.jpg", Kind::Linear, 1024)),
            orm_texture: Some(strips("rough_2k.jpg", Kind::Roughness, 1024)),
            ..base
        }
    };
    let floor = m.add(
        "floor",
        planked(
            tex,
            "white_oak_veneer",
            &["ash_veneer", "oak_veneer_05"],
            [1.30, 1.17, 1.02],
        ),
    );
    let floors = [
        floor,
        m.add(
            "floor 2",
            planked(
                tex,
                "oak_veneer_05",
                &["white_maple_veneer", "ash_veneer"],
                [0.95, 0.88, 0.78],
            ),
        ),
        m.add(
            "floor 3",
            planked(
                tex,
                "grey_oak_veneer_01",
                &["ash_veneer", "white_oak_veneer"],
                [0.62, 0.51, 0.39],
            ),
        ),
    ];
    let glow = if dusk { [9.0, 6.6, 3.8] } else { [0.0; 3] };
    // What glows is dark but for its glow: the probe beside the bulb gave it a white that
    // hid the falloff of its texture.
    let lit = |c: [f32; 3]| if dusk { c.map(|c| c * 0.1) } else { c };
    let print = tex.made(art::atlas(arts));
    let decal = tex.made(contact_texture());
    let goods = tex.made(rooms::goods_texture());
    Common {
        plaster: m.add("plaster", plaster),
        paint: m.add(
            "paint",
            Material {
                base_color: [0.80, 0.79, 0.76],
                roughness: 0.42,
                bevel: BEVEL,
                ..Material::default()
            },
        ),
        // The edges of the bays rounded by 4.8 mm (a shelf of 20 mm keeps its bevel), of the
        // furniture by 6 mm.
        birch: m.add(
            "birch",
            Material {
                bevel: 0.0048,
                ..wood(tex, [1.42, 1.34, 1.22], 0.95, 0.35)
            },
        ),
        oak: m.add(
            "oak",
            Material {
                bevel: 0.006,
                ..wood(tex, [1.22, 1.12, 1.0], 0.9, 0.45)
            },
        ),
        oak_turned: m.add("oak turned", wood(tex, [1.22, 1.12, 1.0], 0.9, 0.45)),
        paint_small: m.add(
            "paint small",
            Material {
                base_color: [0.80, 0.79, 0.76],
                roughness: 0.42,
                bevel: 0.001,
                ..Material::default()
            },
        ),
        floor,
        floors,
        brass: m.add("brass", brass(tex, 0.29)),
        brass_satin: m.add("brass satin", brass(tex, 0.55)),
        steel: m.add(
            "steel",
            Material {
                base_color: [0.05, 0.05, 0.055],
                metalness: 0.6,
                roughness: 0.45,
                ..Material::default()
            },
        ),
        black: m.add("black", plain([0.03, 0.03, 0.03], 0.5)),
        linen: m.add(
            "linen",
            cloth(tex, "rough_linen", [0.62, 0.57, 0.48], 100, 0.8),
        ),
        // The wool of the rugs: their colours come from the image of each rug
        // (`rug_texture`).
        wool: [
            m.add("wool oat", plain([0.55, 0.50, 0.42], 0.97)),
            m.add("wool grey", plain([0.36, 0.36, 0.35], 0.97)),
            m.add("wool rust", plain([0.40, 0.25, 0.17], 0.97)),
        ],
        fabric: m.add("fabric", cloth(tex, "caban", [0.30, 0.34, 0.27], 100, 0.8)),
        bulb: m.add(
            "bulb",
            Material {
                base_color: lit([0.95, 0.90, 0.80]),
                roughness: 0.4,
                emissive: glow.map(|c| c * 1.5),
                glow_pull: Some(BULB_PULL),
                // The lamp of the scene gives the light of the bulb; its glow would count
                // it twice, and light the room evenly in all directions.
                bake_emission: 0.0,
                ..Material::default()
            },
        ),
        shade: m.add(
            "shade",
            Material {
                // The linen glows where the bulb stands behind it, and falls off to a warm dark
                // at the hems: one even glow burnt out to a flat white cone. The bake keeps the
                // light that the linen gives to the wall beside it.
                emissive: glow.map(|c| c * SHADE_GLOW),
                glow_pull: Some(SHADE_PULL),
                emissive_texture: dusk.then(|| tex.made(shade_texture())),
                bake_emission: SHADE_LIGHT / SHADE_GLOW / SHADE_MEAN,
                double_sided: true,
                ..cloth(tex, "rough_linen", lit([0.78, 0.74, 0.66]), 90, 0.7)
            },
        ),
        glow: m.add(
            "glow",
            Material {
                base_color: lit([0.9, 0.85, 0.75]),
                emissive: glow,
                glow_pull: Some(BULB_PULL),
                emissive_texture: dusk.then(|| tex.made(opal_texture())),
                // The spot of the lamp gives the light under the shade.
                bake_emission: 0.0,
                roughness: 0.6,
                double_sided: true,
                ..Material::default()
            },
        ),
        // A white glaze reflects about 0.6 of the light: paler, a pot in a hall seemed to glow.
        ceramic: m.add("ceramic", plain([0.60, 0.58, 0.54], 0.35)),
        soil: m.add("soil", plain([0.06, 0.045, 0.03], 1.0)),
        leaf: m.add("leaf", plain([0.06, 0.16, 0.05], 0.7)),
        print: m.add(
            "print",
            Material {
                base_color: [1.0; 3],
                base_color_texture: Some(print),
                roughness: 0.85,
                ..Material::default()
            },
        ),
        paper: m.add("paper", plain([0.72, 0.68, 0.59], 0.95)),
        goods: m.add(
            "goods",
            Material {
                base_color: [1.0; 3],
                base_color_texture: Some(goods),
                roughness: 0.8,
                ..Material::default()
            },
        ),
        decal: m.add(
            "contact",
            Material {
                base_color: [0.18, 0.17, 0.16],
                base_color_texture: Some(decal),
                decal: true,
                ..Material::default()
            },
        ),
        cloth: m.add("cloth", plain([0.5, 0.5, 0.5], 0.58)),
    }
}

fn rug_texture(k: usize) -> Texture {
    let n = 1024u32;
    let (field, border, figure): ([f32; 3], [f32; 3], [f32; 3]) = match k {
        0 => ([0.46, 0.41, 0.33], [0.22, 0.20, 0.17], [0.62, 0.57, 0.48]),
        1 => ([0.30, 0.30, 0.29], [0.14, 0.14, 0.14], [0.50, 0.49, 0.46]),
        _ => ([0.34, 0.17, 0.10], [0.16, 0.09, 0.06], [0.52, 0.40, 0.30]),
    };
    let srgb = |c: f32| {
        let c = c.clamp(0.0, 1.0);
        let v = if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (v * 255.0).round() as u8
    };
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
    let mottle = |u: f32, v: f32| {
        let (x, y) = (u * 12.0, v * 12.0);
        let (ix, iy) = (x.floor() as u32, y.floor() as u32);
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let h = |a: u32, b: u32| hash(a * 131 + b * 17, 29);
        let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
        let top = h(ix, iy) + (h(ix + 1, iy) - h(ix, iy)) * sx;
        let bottom = h(ix, iy + 1) + (h(ix + 1, iy + 1) - h(ix, iy + 1)) * sx;
        top + (bottom - top) * sy - 0.5
    };
    let px = 1.0 / n as f32;
    let mut rgba = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((x as f32 + 0.5) * px, (y as f32 + 0.5) * px);
            let edge = u.min(1.0 - u).min(v.min(1.0 - v));
            let band = |t: f32, a: f32, b: f32| {
                let w = 1.5 * px;
                ((t - a) / w).clamp(0.0, 1.0) * ((b - t) / w).clamp(0.0, 1.0)
            };
            let (du, dv) = ((u * 9.0).fract() - 0.5, (v * 7.0).fract() - 0.5);
            let d = du.abs() + dv.abs();
            let mut c = mix(field, figure, 0.45 * band(d, 0.15, 0.2));
            c = mix(c, border, band(edge, -1.0, 0.085));
            c = mix(c, mix(border, figure, 0.7), band(edge, 0.035, 0.05));
            c = mix(c, border.map(|b| b * 0.7), band(edge, -1.0, 0.012));
            // The weave: rows of loops of 4 texels (about 8 mm), each loop lit at its top
            // and dark in the gap to the next row and to the next loop, with yarn of an
            // uneven tone. Flat, the rug read as printed vinyl.
            let row = y / 4;
            let shift = if row % 2 == 0 { 0 } else { 3 };
            let knot = (x + shift) / 6;
            let across = ((x + shift) % 6) as f32 / 5.0 * 2.0 - 1.0;
            let down = (y % 4) as f32 / 3.0 * 2.0 - 1.0;
            let gap = 0.5 * across.powi(4) + 0.5 * down * down;
            let yarn = hash(knot.wrapping_mul(7919) ^ row.wrapping_mul(131), 13) - 0.5;
            let line = hash(row, 11) - 0.5;
            let k = 1.12 - 0.34 * gap + 0.1 * line + 0.24 * yarn + 0.14 * mottle(u, v);
            rgba.extend([srgb(c[0] * k), srgb(c[1] * k), srgb(c[2] * k), 255]);
        }
    }
    Texture {
        compressed: None,
        width: n,
        height: n,
        rgba,
        color_space: ryn_render3d::ColorSpace::Srgb,
    }
}

fn srgb_byte(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let v = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (v * 255.0).round() as u8
}

/// An image of `w` × `h` pixels in sRGB from the linear colour at (u, v), each from 0 to 1.
fn image_of(w: u32, h: u32, color: impl Fn(f32, f32) -> [f32; 3]) -> Texture {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let c = color((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
            rgba.extend([srgb_byte(c[0]), srgb_byte(c[1]), srgb_byte(c[2]), 255]);
        }
    }
    Texture {
        compressed: None,
        width: w,
        height: h,
        rgba,
        color_space: ryn_render3d::ColorSpace::Srgb,
    }
}

/// The mean of [`shade_texture`]: the light that a shade gives in the bake does not change
/// with its picture.
const SHADE_MEAN: f32 = 0.61;

/// The glow of a lit linen shade from its lower hem (v 0) to its upper hem (v 1): the
/// brightest a little under its middle, where the bulb stands, warmer and darker to the hems,
/// with the threads of the weave.
fn shade_texture() -> Texture {
    image_of(256, 256, |u, v| {
        let (x, y) = ((u * 256.0) as u32, (v * 256.0) as u32);
        let bulb = 0.28 + 0.72 * (-((v - 0.42) / 0.33).powi(2)).exp();
        let weave = 0.9 + 0.1 * hash(x, 71) + 0.1 * hash(y, 73) - 0.05;
        let hem = if (0.04..0.96).contains(&v) { 1.0 } else { 0.55 };
        let k = bulb * weave * hem;
        [k, k.powf(1.12), k.powf(1.3)]
    })
}

/// The glow of the opal glass under a lamp: bright at the bulb in its middle, darker to its
/// rim.
fn opal_texture() -> Texture {
    image_of(64, 64, |u, v| {
        let r = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt() * 2.0;
        let k = 0.25 + 0.75 * (-(r / 0.6).powi(2)).exp();
        [k, k.powf(1.08), k.powf(1.2)]
    })
}

/// The texture of the contact shadows: dark in the middle, fading out to the edges over
/// the outer third. The red channel is the darkness.
fn contact_texture() -> Texture {
    let n = 64u32;
    let mut rgba = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let d = |i: u32| ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0).abs();
            let (a, b) = ((d(x) - 0.45).max(0.0) / 0.55, (d(y) - 0.45).max(0.0) / 0.55);
            let r = (a * a + b * b).sqrt().min(1.0);
            let k = (1.0 - r).powf(1.6);
            let v = (k * 255.0).round() as u8;
            rgba.extend([v, v, v, 255]);
        }
    }
    Texture {
        compressed: None,
        width: n,
        height: n,
        rgba,
        color_space: ryn_render3d::ColorSpace::Linear,
    }
}

impl Builder<'_> {
    fn mesh(
        &mut self,
        material: usize,
        lighting: MeshLighting,
        density: f32,
        at: Vec3,
    ) -> &mut Mesh {
        let density = if lighting == MeshLighting::Probes {
            0.0
        } else {
            density
        };
        // A surface that only shows the light of a lamp of the scene (a bulb, the glow under
        // a shade, an opal globe) lies around or under the light of its lamp: in the bake it
        // would block that light.
        let m = &self.mats.list[material];
        let hidden = m.bake_emission == 0.0 && m.emissive.iter().any(|&c| c > 0.0);
        self.meshes.get(material, lighting, density, hidden, at)
    }

    /// The material and the tint of cover `k` (each `k` gives one of [`COVERS`]): the cloths of
    /// old bindings.
    fn cover(&self, k: usize) -> (usize, [f32; 3]) {
        const LIST: [[f32; 3]; COVERS] = [
            [0.27, 0.07, 0.06],
            [0.06, 0.10, 0.18],
            [0.11, 0.17, 0.12],
            [0.52, 0.43, 0.30],
            [0.22, 0.21, 0.20],
            [0.62, 0.57, 0.48],
            [0.30, 0.18, 0.10],
            [0.16, 0.22, 0.27],
            [0.40, 0.25, 0.08],
            [0.07, 0.06, 0.06],
        ];
        (self.c.cloth, LIST[k % COVERS].map(|c| c * 2.0))
    }

    fn arch_box(&mut self, material: usize, min: Vec3, max: Vec3, density: f32) {
        self.arch_box_tinted(material, min, max, density, [1.0; 3]);
    }

    fn arch_box_tinted(
        &mut self,
        material: usize,
        min: Vec3,
        max: Vec3,
        density: f32,
        k: [f32; 3],
    ) {
        let size = max - min;
        let s = seed_of(min);
        let tint = self.board_tint(material, s);
        let tint = [tint[0] * k[0], tint[1] * k[1], tint[2] * k[2]];
        let uv = match self.uv_of(material, [size.x, size.y, size.z], s) {
            Uv::Wood {
                size: t,
                grain,
                offset,
            } => Uv::Wood {
                size: t,
                grain,
                offset: self.board_offset(material, min, max, offset),
            },
            uv => uv,
        };
        let bevel = material != self.c.floor;
        self.solids.add(min, max);
        let mesh = self.mesh(material, MeshLighting::LightMap, density, (min + max) * 0.5);
        aabb(mesh, min, max, uv, tint, bevel);
    }

    fn board_tint(&self, material: usize, seed: u32) -> [f32; 3] {
        if material == self.c.birch || material == self.c.oak {
            let t = 0.94 + 0.1 * hash(seed, 3);
            let w = (hash(seed, 4) - 0.5) * 0.04;
            [t * (1.0 + w), t, t * (1.0 - w)]
        } else {
            [1.0; 3]
        }
    }

    /// The offset of the texture of a board of `material` from `lo` to `hi` (its box in the
    /// world): `offset`, unless a board that touches it (within 2 mm) has nearly the same
    /// offset (within 0.025 of the texture, which repeats): then the next of a few steps by
    /// the golden ratio. No two touching boards show the same part of the wood
    /// (`docs/library/3d.md`, "Realism checks"); the random offsets of 3,840 touching pairs
    /// of 10,000 books gave two such pairs.
    fn board_offset(&mut self, material: usize, lo: Vec3, hi: Vec3, offset: [f32; 2]) -> [f32; 2] {
        let (lo, hi) = (lo.to_array(), hi.to_array());
        let cell = |p: [f32; 3]| p.map(|v| (v / 0.5).floor() as i32);
        let (c0, c1) = (cell(lo.map(|v| v - 0.002)), cell(hi.map(|v| v + 0.002)));
        let same = |a: [f32; 2], b: [f32; 2]| {
            (0..2).all(|k| {
                let d = (a[k] - b[k]).rem_euclid(1.0);
                d.min(1.0 - d) < 0.025
            })
        };
        let mut offset = offset;
        for step in 0..8 {
            let mut taken = false;
            for x in c0[0]..=c1[0] {
                for y in c0[1]..=c1[1] {
                    for z in c0[2]..=c1[2] {
                        for (a, b, o) in self
                            .boards
                            .get(&(material, [x, y, z]))
                            .into_iter()
                            .flatten()
                        {
                            let touch =
                                (0..3).all(|k| lo[k] <= b[k] + 0.002 && a[k] <= hi[k] + 0.002);
                            taken |= touch && same(*o, offset);
                        }
                    }
                }
            }
            if !taken {
                break;
            }
            offset = [
                offset[0] + 0.381_966 * (step + 1) as f32,
                offset[1] + 0.618_034 * (step + 1) as f32,
            ];
        }
        let (c0, c1) = (cell(lo), cell(hi));
        for x in c0[0]..=c1[0] {
            for y in c0[1]..=c1[1] {
                for z in c0[2]..=c1[2] {
                    self.boards
                        .entry((material, [x, y, z]))
                        .or_default()
                        .push((lo, hi, offset));
                }
            }
        }
        offset
    }

    /// The texture coordinates of a box: wood along its longest side, at its own place in
    /// the texture; plaster in metres.
    fn uv_of(&self, material: usize, size: [f32; 3], seed: u32) -> Uv {
        let offset = [hash(seed, 1) * 7.0, hash(seed, 2) * 7.0];
        if material == self.c.birch || material == self.c.oak {
            Uv::Wood {
                size: 1.2,
                grain: geometry::longest(size),
                offset,
            }
        } else if material == self.c.floor {
            Uv::Metres {
                size: 1.0,
                offset: [0.0; 2],
            }
        } else {
            Uv::Metres { size: 1.6, offset }
        }
    }

    fn finish(mut self) -> (Scene, Vec<String>) {
        self.meshes.drop_covered(&self.solids);
        let l = self.l;
        let books = self.books;
        let arch = &l.architecture;
        let s = arch.sun;
        let dusk = self.light == Light::Dusk;
        let (sun, lamps, background, sky, ambient, intensity) = if dusk {
            (
                None,
                dusk_lamps(l).into_iter().chain(self.extra_lamps).collect(),
                [0.010, 0.016, 0.045],
                Sky {
                    // The last light of the sky: blue, but less so than it looks through a
                    // window, as a camera balanced for the lamps sees it inside. It is
                    // faint: the lamps light the rooms, not the sky.
                    zenith: [0.007, 0.0095, 0.019],
                    horizon: [0.0085, 0.0105, 0.0155],
                    ground: [0.002, 0.002, 0.0025],
                },
                [0.024, 0.025, 0.032],
                1.4,
            )
        } else {
            (
                Some(Sun {
                    direction: f3(s.direction),
                    color: [1.0, 0.94, 0.86],
                    intensity: 6.0,
                    shadow: Some(SunShadow {
                        center: f3(s.target),
                        radius: s.extent as f32,
                        map_size: if s.extent > 12.0 { 4096 } else { 2048 },
                    }),
                }),
                Vec::new(),
                [0.55, 0.75, 1.1],
                Sky {
                    zenith: [0.45, 0.65, 1.15],
                    horizon: [0.95, 1.0, 1.05],
                    ground: [0.22, 0.24, 0.16],
                },
                [0.30, 0.30, 0.29],
                1.6,
            )
        };
        let interior = arch.rooms.iter().map(|r| (f3(r.min), f3(r.max))).collect();
        let reflection_probes = arch
            .rooms
            .iter()
            .flat_map(|r| reflection_probes(f3(r.min), f3(r.max)))
            .collect();
        let scene = Scene {
            meshes: self.meshes.finish(),
            materials: self.mats.list,
            textures: self.tex.finish(),
            books,
            sun,
            lamps,
            environment: Environment {
                probe: Some(f3(l.spawn.eye)),
                intensity,
                ambient,
                size: 128,
            },
            background,
            sky: Some(sky),
            interior,
            // A camera exposes for the walls of a room.
            level_materials: vec![self.c.plaster],
            reflection_probes,
        };
        (scene, self.mats.names)
    }
}

const PROBE_SPAN: f32 = 12.0;

/// The reflection probes of a room of the box (min, max) (`docs/engine/render3d.md`, "Reflection
/// probes"): one for each part of at most [`PROBE_SPAN`] along its longer side, at the
/// height of the eye (or half the room, if it is lower). Each part takes the reflections of
/// its own probe, and the walls of the whole room correct their parallax.
pub fn reflection_probes(min: [f32; 3], max: [f32; 3]) -> Vec<ReflectionProbe> {
    let size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    let axis = if size[0] >= size[2] { 0 } else { 2 };
    let parts = (size[axis] / PROBE_SPAN).ceil().max(1.0) as usize;
    let step = size[axis] / parts as f32;
    (0..parts)
        .map(|k| {
            let (mut lo, mut hi) = (min, max);
            lo[axis] = min[axis] + step * k as f32;
            hi[axis] = lo[axis] + step;
            let capture = [
                (lo[0] + hi[0]) / 2.0,
                min[1] + (size[1] / 2.0).min(1.6),
                (lo[2] + hi[2]) / 2.0,
            ];
            ReflectionProbe {
                capture,
                bounds: (min, max),
                influence: (lo, hi),
            }
        })
        .collect()
}

/// The lamps of the renderer at dusk: every lamp of the layout. The bake lights the rooms
/// with all of them; each frame adds the highlights of the nearest
/// ([`ryn_render3d::MAX_LAMPS`]).
fn dusk_lamps(l: &layout::Library3d) -> Vec<Lamp> {
    l.architecture.lamps.iter().flat_map(render_lamps).collect()
}

/// The pendants that the builder adds to those of the layout. A room of the home library:
/// one over its middle. The hall of the grand hall: a row along the middle of
/// its long axis,
/// about every 6 m, each 3.4 m over the floor on a cord from the ceiling. A place where the
/// cord would pass through a beam, a gallery, or a bridge moves along the row, or has no
/// pendant. The foot of each flight of stairs: one in front of its first step.
fn added_pendants(l: &layout::Library3d) -> Vec<layout::Lamp> {
    let arch = &l.architecture;
    let mut out = Vec::new();
    // A room of the home library: one pendant over its middle, 2.15 m over the floor, if the
    // layout hangs none in it. (The nook is small: its floor lamp and picture lights do.)
    for room in arch
        .rooms
        .iter()
        .filter(|r| r.kind == layout::RoomKind::Home)
    {
        let inside =
            |p: V64| p.x > room.min.x && p.x < room.max.x && p.z > room.min.z && p.z < room.max.z;
        let hung = arch
            .lamps
            .iter()
            .any(|l| l.kind == LampKind::Pendant && inside(l.position));
        if !hung && room.max.y - room.min.y > 2.6 {
            out.push(layout::Lamp {
                kind: LampKind::Pendant,
                position: V64::new(
                    (room.min.x + room.max.x) / 2.0,
                    room.min.y + 2.15,
                    (room.min.z + room.max.z) / 2.0,
                ),
                ceiling: Some(room.max.y),
            });
        }
    }
    for g in arch
        .slabs
        .iter()
        .filter(|s| s.part == layout::Part::Gallery)
    {
        let along_x = g.max.x - g.min.x >= g.max.z - g.min.z;
        let (a0, a1) = if along_x {
            (g.min.x, g.max.x)
        } else {
            (g.min.z, g.max.z)
        };
        let across = if along_x {
            (g.min.z + g.max.z) / 2.0
        } else {
            (g.min.x + g.max.x) / 2.0
        };
        let shade = g.max.y + 2.55;
        let length = a1 - a0 - 2.0;
        if length <= 0.0 {
            continue;
        }
        let n = (length / 6.0).round().max(1.0) as usize;
        for k in 0..n {
            let t = a0 + 1.0 + length * (k as f64 + 0.5) / n as f64;
            let (x, z) = if along_x { (t, across) } else { (across, t) };
            let above = |s: &&layout::Slab| {
                x > s.min.x && x < s.max.x && z > s.min.z && z < s.max.z && s.min.y > shade
            };
            let ceiling = arch
                .slabs
                .iter()
                .filter(above)
                .map(|s| s.min.y)
                .fold(f64::INFINITY, f64::min)
                .min(
                    arch.rooms
                        .iter()
                        .filter(|r| r.kind == layout::RoomKind::Hall)
                        .map(|r| r.max.y)
                        .fold(f64::INFINITY, f64::min),
                );
            if ceiling.is_finite() && ceiling - shade > 0.3 {
                out.push(layout::Lamp {
                    kind: LampKind::Pendant,
                    position: V64::new(x, shade, z),
                    ceiling: Some(ceiling),
                });
            }
        }
    }
    for room in arch
        .rooms
        .iter()
        .filter(|r| r.kind == layout::RoomKind::Hall)
    {
        let (min, max) = (room.min, room.max);
        let along_x = max.x - min.x >= max.z - min.z;
        let (a0, a1) = if along_x {
            (min.x, max.x)
        } else {
            (min.z, max.z)
        };
        let across = if along_x {
            (min.z + max.z) / 2.0
        } else {
            (min.x + max.x) / 2.0
        };
        let shade = min.y + 3.4;
        let ceiling = max.y;
        if ceiling - shade < 1.0 {
            continue;
        }
        let at = |t: f64| {
            if along_x { (t, across) } else { (across, t) }
        };
        let free = |t: f64| {
            let (x, z) = at(t);
            arch.slabs.iter().all(|s| {
                let over = x > s.min.x - 0.3
                    && x < s.max.x + 0.3
                    && z > s.min.z - 0.3
                    && z < s.max.z + 0.3;
                // The ceiling itself, and what is under the shade, do not count.
                !over || s.max.y <= shade + 0.3 || s.min.y >= ceiling - 0.02
            })
        };
        let length = a1 - a0 - 4.0;
        if length <= 0.0 {
            continue;
        }
        let n = (length / 6.0).round().max(1.0) as usize;
        for k in 0..n {
            let t = a0 + 2.0 + length * (k as f64 + 0.5) / n as f64;
            let found = (0..=6)
                .flat_map(|d| [t + d as f64 * 0.25, t - d as f64 * 0.25])
                .find(|&t| free(t));
            if let Some(t) = found {
                let (x, z) = at(t);
                out.push(layout::Lamp {
                    kind: LampKind::Pendant,
                    position: V64::new(x, shade, z),
                    ceiling: Some(ceiling),
                });
            }
        }
    }
    // The foot of each flight of stairs: a pendant 2.6 m over the floor, 0.9 m in front of
    // the first step, on a cord from the slab or the ceiling above it. The foot of a stair
    // was the darkest place of the grand hall at dusk.
    for f in &arch.flights {
        let x = (f.min.x + f.max.x) / 2.0;
        let z = if f.climbs > 0.0 { f.min.z } else { f.max.z } - f.climbs * 0.9;
        let shade = f.foot + 2.6;
        let ceiling = arch
            .slabs
            .iter()
            .filter(|s| x > s.min.x && x < s.max.x && z > s.min.z && z < s.max.z && s.min.y > shade)
            .map(|s| s.min.y)
            .chain(
                arch.rooms
                    .iter()
                    .filter(|r| {
                        x > r.min.x && x < r.max.x && z > r.min.z && z < r.max.z && r.max.y > shade
                    })
                    .map(|r| r.max.y),
            )
            .fold(f64::INFINITY, f64::min);
        if ceiling.is_finite() && ceiling - shade > 0.3 {
            out.push(layout::Lamp {
                kind: LampKind::Pendant,
                position: V64::new(x, shade, z),
                ceiling: Some(ceiling),
            });
        }
    }
    out
}

/// The box (min, max) of the parts of a model whose name passes `parts`, without the parts
/// of a transparent material, in its own units.
fn model_bounds(name: &str, parts: &dyn Fn(&str) -> bool) -> Option<([f32; 3], [f32; 3])> {
    let model = assets::model(name)?;
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in model.parts.iter().filter(|p| parts(&p.name)) {
        if model.materials.get(p.material).is_some_and(|m| m.blend) {
            continue;
        }
        for q in &p.positions {
            for i in 0..3 {
                lo[i] = lo[i].min(q[i]);
                hi[i] = hi[i].max(q[i]);
            }
        }
    }
    (lo[0] <= hi[0]).then_some((lo, hi))
}

fn model_size(name: &str) -> Option<[f32; 3]> {
    let model = assets::model(name)?;
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in &model.parts {
        for q in &p.positions {
            for i in 0..3 {
                lo[i] = lo[i].min(q[i]);
                hi[i] = hi[i].max(q[i]);
            }
        }
    }
    (lo[0] <= hi[0]).then(|| [0, 1, 2].map(|i| (hi[i] - lo[i]).max(1e-4)))
}

/// The lamps of the renderer for a lamp of the layout. A shade sends the light of a pendant
/// and of a table lamp down, in a cone that makes a pool of light under it. The linen shade
/// of a floor lamp sends most of its light down and some up through its open top.
///
/// The limits of the values: at an intensity of 1.8 of the table lamp, the top of a
/// reading table burnt out under each lamp. An up-light of 0.9 of the floor lamp in a cone
/// of 0.95 rad made a bright pool on the ceiling that showed in the window glass at dusk as
/// a glare ring. At intensities of 8, 1.3, and 2.2, the lamps barely lit the area around
/// them; at 10, the pendant burnt the table under it out to white. With wider cones of the
/// pendant (0.5 to 1.15 rad), the light of a pendant 3.4 m up reached 7 m around it, with no
/// pool of light.
fn render_lamps(lamp: &layout::Lamp) -> Vec<Lamp> {
    let spot = |intensity: f32, at: V64, down: bool, inner: f32, outer: f32| Lamp {
        position: f3(at),
        color: LAMP_COLOR,
        intensity,
        range: 7.0,
        kind: RenderLampKind::Spot {
            direction: [0.0, if down { -1.0 } else { 1.0 }, 0.0],
            inner_angle: inner,
            outer_angle: outer,
        },
    };
    match lamp.kind {
        // The wide cone lights the walls and the shelves too. With a narrower one and stronger
        // table lamps, the table tops burnt out before the room was bright enough.
        LampKind::Pendant => vec![spot(
            7.5,
            lamp.position - V64::new(0.0, 0.05, 0.0),
            true,
            0.3,
            1.15,
        )],
        LampKind::Table => vec![spot(
            0.55,
            lamp.position - V64::new(0.0, 0.04, 0.0),
            true,
            0.4,
            0.95,
        )],
        LampKind::Floor => vec![
            spot(3.0, lamp.position, true, 0.45, 1.0),
            spot(
                0.3,
                lamp.position + V64::new(0.0, 0.05, 0.0),
                false,
                0.3,
                1.2,
            ),
        ],
    }
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
