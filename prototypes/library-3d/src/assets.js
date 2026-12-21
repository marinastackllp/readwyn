// The photo assets of the prototype: PBR textures, HDR skies, and glTF models. All are CC0 (Poly
// Haven). `tools/fetch-library3d-assets` downloads them into .tools/library3d/, which git ignores;
// the server serves the repository root, so the page loads them from /.tools/library3d/. Without
// them, the page falls back to the procedural textures and shapes (src/textures.js,
// src/furniture.js).

import * as THREE from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { RGBELoader } from 'three/addons/loaders/RGBELoader.js';

export const ROOT = '/.tools/library3d/';

export const TEXTURES = ['white_maple_veneer', 'ash_veneer', 'white_oak_veneer', 'plastered_wall_04', 'rough_linen', 'poly_wool_herringbone', 'caban'];

export const MODELS = ['modern_arm_chair_01', 'mid_century_lounge_chair', 'Ottoman_01', 'side_table_01', 'potted_plant_01', 'potted_plant_02',
  'potted_plant_04', 'pachira_aquatica_01', 'planter_pot_clay', 'ceramic_vase_01', 'ceramic_vase_02', 'ceramic_vase_03',
  'ceramic_vase_04', 'brass_vase_03', 'brass_pot_01', 'wooden_bowl_01', 'wicker_basket_01', 'wicker_basket_02',
  'throw_pillows_01', 'round_spectacles', 'magnifying_glass_01', 'office_notepads', 'standing_picture_frame_01',
  'desk_lamp_arm_01', 'book_encyclopedia_set_01', 'modern_ceiling_lamp_01', 'jug_01', 'antique_ceramic_vase_01'];

// The skies: an HDR panorama for the light, and the tone-mapped 8k photograph of the same place
// for the view out of the windows.
export const SKIES = {
  day: { name: 'lilienstein' },
  forest: { name: 'epping_forest_02' },
  dusk: { name: 'pond_bridge_night' },
};

export const assets = { ok: false, textures: {}, models: {}, skies: {} };

let maxAniso = 8;

function loadTexture(url, srgb) {
  return new THREE.TextureLoader().loadAsync(url).then((t) => {
    t.colorSpace = srgb ? THREE.SRGBColorSpace : THREE.NoColorSpace;
    t.wrapS = t.wrapT = THREE.RepeatWrapping;
    t.anisotropy = maxAniso;
    return t;
  });
}

// Loads everything that the scenes need. Returns false if the assets are missing.
export async function loadAssets(renderer) {
  maxAniso = renderer.capabilities.getMaxAnisotropy();
  try {
    const probe = await fetch(ROOT + `hdri/${SKIES.day.name}_1k.hdr`, { method: 'HEAD' });
    if (!probe.ok) throw new Error('missing');
  } catch {
    console.warn('No assets in .tools/library3d/ (run tools/fetch-library3d-assets): procedural textures only.');
    return false;
  }
  const jobs = [];
  for (const t of TEXTURES) {
    const base = `${ROOT}textures/${t}/${t}`;
    jobs.push(Promise.all([loadTexture(`${base}_diff_2k.jpg`, true), loadTexture(`${base}_nor_gl_2k.jpg`, false), loadTexture(`${base}_rough_2k.jpg`, false)])
      .then(([map, normalMap, roughnessMap]) => { assets.textures[t] = { map, normalMap, roughnessMap }; }));
  }
  const gltf = new GLTFLoader();
  for (const m of MODELS) {
    jobs.push(gltf.loadAsync(`${ROOT}models/${m}/${m}_1k.gltf`).then((g) => {
      g.scene.traverse((o) => {
        if (o.isMesh) {
          o.castShadow = o.receiveShadow = true;
          for (const mat of Array.isArray(o.material) ? o.material : [o.material]) {
            for (const k of ['map', 'normalMap', 'roughnessMap', 'metalnessMap', 'aoMap']) if (mat[k]) mat[k].anisotropy = maxAniso;
          }
        }
      });
      assets.models[m] = g.scene;
    }).catch((e) => console.warn('model', m, e)));
  }
  await Promise.all(jobs);
  assets.ok = true;
  return true;
}

// The HDR panorama of a sky (for the bake), loaded once.
export async function loadSky(key) {
  const s = SKIES[key];
  if (assets.skies[key]) return assets.skies[key];
  const hdr = await new RGBELoader().setDataType(THREE.FloatType).loadAsync(`${ROOT}hdri/${s.name}_1k.hdr`);
  const view = await loadTexture(`${ROOT}hdri/${s.name}.jpg`, true);
  view.wrapT = THREE.ClampToEdgeWrapping;
  view.generateMipmaps = true;
  view.minFilter = THREE.LinearMipmapLinearFilter;
  assets.skies[key] = { hdr, view };
  return assets.skies[key];
}

// A copy of a model, scaled so that its height is `height` metres (or by `scale`), standing on y = 0
// at its centre.
export function model(name, { height = null, scale = 1 } = {}) {
  const src = assets.models[name];
  if (!src) return null;
  const g = src.clone(true);
  const box = new THREE.Box3().setFromObject(g);
  const k = height ? height / (box.max.y - box.min.y) : scale;
  const holder = new THREE.Group();
  g.scale.multiplyScalar(k);
  const c = box.getCenter(new THREE.Vector3());
  g.position.set(-c.x * k, -box.min.y * k, -c.z * k);
  holder.add(g);
  holder.userData.model = name;
  holder.userData.size = new THREE.Vector3().subVectors(box.max, box.min).multiplyScalar(k);
  return holder;
}
