/**
 * Opening scene of the home page: the two layers of the logo, built from about 2 600 small
 * hexagonal cells around the orange core. The scroll position breaks the classical layer, then
 * the post-quantum one; the core stays sealed until both are broken.
 *
 * All cell motion runs in the vertex shader: JavaScript only moves a few uniforms. This module
 * is the only one that imports three.js; src/scripts/accueil.ts loads it on demand.
 */
import {
  AdditiveBlending, AmbientLight, BufferAttribute, BufferGeometry, CanvasTexture, Color, CylinderGeometry,
  DirectionalLight, ExtrudeGeometry, Group, InstancedBufferAttribute, InstancedMesh, Matrix4, Mesh,
  MeshStandardMaterial, PerspectiveCamera, Plane, PMREMGenerator, PointLight, Points, PointsMaterial,
  Raycaster, Scene, Shape, Sprite, SpriteMaterial, SRGBColorSpace, Vector2, Vector3, WebGLRenderer, ACESFilmicToneMapping,
  BoxGeometry, MeshBasicMaterial, BackSide, type IUniform, type Texture,
} from 'three';

const BRUME = 0xa9b4ba, GLACIER = 0x8fb3c2, BRAISE = 0xef753c;
const clamp = (x: number, a = 0, b = 1): number => Math.min(b, Math.max(a, x));
const lerp = (a: number, b: number, t: number): number => a + (b - a) * t;
const smooth = (p: number, a: number, b: number): number => { const t = clamp((p - a) / (b - a)); return t * t * (3 - 2 * t); };
const outExpo = (t: number): number => (t >= 1 ? 1 : 1 - Math.pow(2, -10 * t));

/* deterministic noise so every visit draws the same object */
let seed = 7;
const rnd = (): number => ((seed = (seed * 16807) % 2147483647) - 1) / 2147483646;

/* pointy-top hexagon "radius" of a point, and its perimeter fraction clockwise from the top (as in the logo) */
function hexRadius(x: number, y: number): number {
  const s = Math.sqrt(3) / 2;
  return Math.max(Math.abs(x), Math.abs(x * 0.5 + y * s), Math.abs(-x * 0.5 + y * s)) / s;
}
function hexFraction(x: number, y: number): number {
  let a = Math.PI / 2 - Math.atan2(y, x); if (a < 0) a += Math.PI * 2;
  const side = Math.min(5, Math.floor(a / (Math.PI / 3)));
  const l = a - side * Math.PI / 3 - Math.PI / 6;
  return (side + 0.5 + Math.tan(l) / (2 * Math.tan(Math.PI / 6))) / 6;
}

const VERT_HEAD = `
attribute vec3 aCell; attribute vec4 aRand;
uniform float uIntro, uBreak, uTime, uWave, uCalm; uniform vec3 uPointer; uniform float uPush;
varying float vHot; varying float vEdge;
mat3 rotAxis(vec3 a, float t){ float c=cos(t), s=sin(t), o=1.-c; return mat3(
 o*a.x*a.x+c, o*a.x*a.y+a.z*s, o*a.z*a.x-a.y*s, o*a.x*a.y-a.z*s, o*a.y*a.y+c, o*a.y*a.z+a.x*s, o*a.z*a.x+a.y*s, o*a.y*a.z-a.x*s, o*a.z*a.z+c); }
`;
const VERT_NORMAL = `
vec3 axis = normalize(aRand.xyz - .5 + vec3(.001));
float ang = atan(aCell.y, aCell.x);
float di = clamp((1.-uIntro)*1.7 - aRand.x*.7, 0., 1.); di = di*di*di;
float db = clamp(uBreak*1.75 - (aRand.y*.45 + .3*(.5+.5*sin(ang*2.+1.3))), 0., 1.); 
float k = db*db*(3.-2.*db);
mat3 R = rotAxis(axis, di*5. + k*(3.+7.*aRand.w));
vec3 objectNormal = R * vec3(normal);
#ifdef USE_TANGENT
vec3 objectTangent = vec3(tangent.xyz);
#endif
`;
const VERT_POS = `
float rad = length(aCell.xy);
vec2 dir = aCell.xy / max(rad,.001);
float breathe = sin(uTime*.7 + ang*3. + rad*2.2)*.022*uCalm;
float front = exp(-pow((rad - uWave)*3.2, 2.));
float dp = distance(aCell.xy, uPointer.xy);
float push = exp(-dp*dp*3.4)*uPush;
vHot = clamp(push*.9 + front*.55 + db*(1.-db)*1.6, 0., 1.);
vEdge = aRand.w;
vec3 lift = vec3(dir*(push*.10), breathe + (aRand.z-.5)*.10 + front*.34 + push*.62);
vec3 fly = vec3(dir*(2.2+6.4*aRand.y)*k + vec2(aRand.x-.5, aRand.z-.5)*3.2*k, (aRand.w*9. - 1.6)*k);
vec3 from = vec3(dir*(2.+7.*aRand.z) , 3.+9.*aRand.w)*di;
vec3 transformed = R * (vec3(position) * (1.-.62*k)) + aCell + lift + fly + from;
`;

function layerGeometry(rIn: number, rOut: number, gapCenter: number, gap: number, depth: number, pitch: number): { geo: BufferGeometry; count: number } {
  const cells: number[] = [], rands: number[] = [];
  const dx = pitch, dy = pitch * Math.sqrt(3) / 2;
  const n = Math.ceil(rOut / dy) + 1;
  for (let j = -n; j <= n; j++) for (let i = -n * 2; i <= n * 2; i++) {
    const x = i * dx + (j & 1 ? dx / 2 : 0), y = j * dy, r = hexRadius(x, y);
    if (r < rIn || r > rOut) continue;
    let d = Math.abs(hexFraction(x, y) - gapCenter); d = Math.min(d, 1 - d);
    if (d < gap / 2) continue;
    for (let z = 0; z < depth; z++) { cells.push(x, y, -z * pitch * 1.25); rands.push(rnd(), rnd(), rnd(), rnd()); }
  }
  const g = new CylinderGeometry(pitch * 0.53, pitch * 0.53, pitch * 1.15, 6, 1);
  g.rotateX(Math.PI / 2); // flat faces toward the viewer, pointy-top like the logo
  const flat = g.toNonIndexed(); flat.computeVertexNormals();
  flat.setAttribute('aCell', new InstancedBufferAttribute(new Float32Array(cells), 3));
  flat.setAttribute('aRand', new InstancedBufferAttribute(new Float32Array(rands), 4));
  return { geo: flat, count: cells.length / 3 };
}

interface CellUniforms {
  uIntro: IUniform<number>; uBreak: IUniform<number>; uTime: IUniform<number>; uWave: IUniform<number>;
  uCalm: IUniform<number>; uPointer: IUniform<Vector3>; uPush: IUniform<number>;
}

function cellMaterial(color: number, rough: number): { material: MeshStandardMaterial; u: CellUniforms } {
  const m = new MeshStandardMaterial({ color, metalness: 0.42, roughness: rough });
  const u: CellUniforms = {
    uIntro: { value: 0 }, uBreak: { value: 0 }, uTime: { value: 0 }, uWave: { value: 9 }, uCalm: { value: 1 },
    uPointer: { value: new Vector3(99, 99, 0) }, uPush: { value: 0 },
  };
  m.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, u);
    s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\n' + VERT_HEAD)
      .replace('#include <beginnormal_vertex>', VERT_NORMAL).replace('#include <begin_vertex>', VERT_POS);
    s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying float vHot; varying float vEdge;')
      .replace('#include <color_fragment>', '#include <color_fragment>\ndiffuseColor.rgb *= .62 + .5*vEdge;')
      .replace('#include <emissivemap_fragment>', '#include <emissivemap_fragment>\ntotalEmissiveRadiance += vec3(.86,.23,.055)*vHot*1.15;');
  };
  return { material: m, u };
}

/* small studio: three soft boxes reflected by the metal */
function studio(renderer: WebGLRenderer): Texture {
  const s = new Scene();
  s.add(new Mesh(new BoxGeometry(20, 20, 20), new MeshBasicMaterial({ color: 0x0c0f11, side: BackSide })));
  const box = (c: number, k: number, w: number, h: number, x: number, y: number, z: number): void => { const m = new Mesh(new BoxGeometry(w, h, 0.1), new MeshBasicMaterial({ color: new Color(c).multiplyScalar(k) })); m.position.set(x, y, z); m.lookAt(0, 0, 0); s.add(m); };
  box(0xeaf2f6, 9, 7, 3, -5, 8, 5); box(0x8fb3c2, 5, 3, 10, 9, 0, 3); box(0xdfe8ec, 3, 10, 2, 0, -9, 4); box(0xef753c, 2.2, 3, 3, -8, -3, 4);
  const p = new PMREMGenerator(renderer), t = p.fromScene(s, 0.03).texture; p.dispose(); return t;
}

function glowTexture(): CanvasTexture {
  const c = document.createElement('canvas'); c.width = c.height = 256; const x = c.getContext('2d')!;
  const g = x.createRadialGradient(128, 128, 0, 128, 128, 128);
  g.addColorStop(0, 'rgba(239,117,60,.75)'); g.addColorStop(.25, 'rgba(239,117,60,.28)'); g.addColorStop(.6, 'rgba(239,117,60,.06)'); g.addColorStop(1, 'rgba(239,117,60,0)');
  x.fillStyle = g; x.fillRect(0, 0, 256, 256); const t = new CanvasTexture(c); t.colorSpace = SRGBColorSpace; return t;
}

/** Portrait screens: the ring sits under the text instead of beside it (same rule in accueil.css). */
export const TALL = '(max-width: 51.25rem), (max-aspect-ratio: 9/10)';

type Key = readonly [p: number, x: number, y: number, z: number, ry: number, rx: number];

export interface VaultScene {
  canvas: HTMLCanvasElement;
  /** Scroll progress of the opening, 0 to 1. */
  setProgress(p: number): void;
  setPointer(x: number, y: number): void;
  leave(): void;
  /** Layers broken by the visitor ([classical, post-quantum]), or null to follow the scroll. */
  setBroken(v: readonly [boolean, boolean] | null): void;
  setActive(on: boolean): void;
  dispose(): void;
}

/** Draws in `canvas`. `poster` freezes the opening frame, centred, for the static image. */
export function createVaultScene(canvas: HTMLCanvasElement, poster = false): VaultScene {
  const renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: 'high-performance' });
  renderer.outputColorSpace = SRGBColorSpace; renderer.toneMapping = ACESFilmicToneMapping; renderer.toneMappingExposure = 1.05; renderer.setClearColor(0, 0);
  const scene = new Scene(); scene.environment = studio(renderer); scene.environmentIntensity = 1.0;
  const camera = new PerspectiveCamera(32, 1, 0.05, 80);
  scene.add(new AmbientLight(0xffffff, 0.12));
  const key = new DirectionalLight(0xe6eef2, 2.6); key.position.set(-4, 6, 7); scene.add(key);
  const rim = new DirectionalLight(GLACIER, 1.2); rim.position.set(6, -3, 2); scene.add(rim);

  const root = new Group(); scene.add(root);
  /* logo proportions: outer stroke 24.5–29.5, inner 14.5–19.5, core 7 (units of the 64 px mark), openings as drawn */
  const U = 1 / 10;
  const outer = layerGeometry(24.3 * U, 29.6 * U, (34.5 + 46.5) / 2 / 162, 12.5 / 162, 3, 0.135);
  const inner = layerGeometry(14.3 * U, 19.6 * U, (71.5 + 81.5) / 2 / 102, 11 / 102, 3, 0.135);
  const cellsOf = [cellMaterial(0xe9eff2, 0.34), cellMaterial(0x8fa3ad, 0.3)] as const;
  const id = new Matrix4();
  [outer, inner].forEach((l, i) => {
    const m = new InstancedMesh(l.geo, cellsOf[i]!.material, l.count); m.frustumCulled = false;
    for (let k = 0; k < l.count; k++) m.setMatrixAt(k, id);
    root.add(m);
  });

  const hex = new Shape();
  for (let i = 0; i < 6; i++) {
    const a = Math.PI / 2 - i * Math.PI / 3, r = 7 * U;
    if (i) hex.lineTo(Math.cos(a) * r, Math.sin(a) * r);
    else hex.moveTo(Math.cos(a) * r, Math.sin(a) * r);
  }
  const coreGeo = new ExtrudeGeometry(hex, { depth: 0.34, bevelEnabled: true, bevelThickness: 0.05, bevelSize: 0.045, bevelSegments: 3 }); coreGeo.translate(0, 0, -0.17);
  const coreMat = new MeshBasicMaterial({ color: BRAISE, toneMapped: false });
  coreMat.onBeforeCompile = (s) => { // flat brand colour on the face, darker on the sides
    s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying float vF;').replace('#include <begin_vertex>', '#include <begin_vertex>\nvF = normal.z;');
    s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying float vF;').replace('#include <color_fragment>', '#include <color_fragment>\ndiffuseColor.rgb *= mix(.55, 1., smoothstep(.2,.95,vF));');
  };
  const core = new Mesh(coreGeo, coreMat); root.add(core);
  const light = new PointLight(0xff7a3a, 14, 6, 1.7); light.position.z = 0.5; root.add(light);
  const glow = new Sprite(new SpriteMaterial({ map: glowTexture(), blending: AdditiveBlending, depthWrite: false, transparent: true })); glow.scale.setScalar(4.2); glow.position.z = -0.4; root.add(glow);

  const dust = new Float32Array(420 * 3);
  for (let i = 0; i < 420; i++) { dust[i * 3] = (rnd() - .5) * 26; dust[i * 3 + 1] = (rnd() - .5) * 16; dust[i * 3 + 2] = -9 + rnd() * 15; }
  const dg = new BufferGeometry(); dg.setAttribute('position', new BufferAttribute(dust, 3));
  const dustPts = new Points(dg, new PointsMaterial({ color: BRUME, size: 0.028, transparent: true, opacity: 0.45, depthWrite: false })); if (!poster) scene.add(dustPts);

  const tall = window.matchMedia(TALL);
  const S = {
    p: 0, outer: 0, inner: 0, open: 0, intro: poster ? 1 : 0, w: 0, h: 0, ratio: 1.75,
    px: 99, py: 99, tx: 0, ty: 0, rx: 0, ry: 0, push: 0, pushT: 0, t0: 0, easeUntil: 0,
    manual: null as readonly [boolean, boolean] | null, run: false, raf: 0, last: 0, slow: 0,
  };
  const ray = new Raycaster(), plane = new Plane(new Vector3(0, 0, 1), 0), hit = new Vector3(99, 99, 0), ndc = new Vector2();

  function size(): void {
    const w = canvas.clientWidth || 1, h = canvas.clientHeight || 1;
    if (w === S.w && h === S.h) return;
    S.w = w; S.h = h;
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, S.ratio));
    renderer.setSize(w, h, false);
    camera.aspect = w / h; camera.updateProjectionMatrix();
  }

  /** Placement along the scroll: x, y in half-viewport units, z = camera distance, then rotations. */
  function place(p: number): { x: number; y: number; z: number; ry: number; rx: number } {
    const low = S.h < 700, by = low ? 0.27 : 0.17, bz = low ? 24 : 19.6;
    const K: readonly Key[] = tall.matches
      ? [[0, .08, -1.12, 17, -.3, .3], [.13, 0, .30, 24.5, .3, .12], [.50, 0, .30, 24.5, -.3, .12], [.67, 0, .36, 28, 0, 0], [.81, 0, .36, 28, 0, 0], [.89, 0, 0, 12, 0, 0], [1, 0, 0, 1.6, 0, 0]]
      : [[0, .60, -.09, 11.3, -.5, .2], [.14, -.40, 0, 11.8, .42, .1], [.36, -.40, 0, 11.8, .3, .05], [.52, .42, 0, 11.8, -.38, .05], [.67, 0, by, bz, 0, 0], [.81, 0, by, bz, 0, 0], [.89, 0, 0, 10, 0, 0], [1, 0, 0, 1.6, 0, 0]];
    let i = 0;
    while (i < K.length - 2 && p > K[i + 1]![0]) i++;
    const a = K[i]!, b = K[i + 1]!, t = smooth(p, a[0], b[0]);
    const tz = i === K.length - 2 ? t * t * 0.4 + t * 0.6 : t;
    return { x: lerp(a[1], b[1], t), y: lerp(a[2], b[2], t), z: lerp(a[3], b[3], tz), ry: lerp(a[4], b[4], t), rx: lerp(a[5], b[5], t) };
  }

  function frame(now: number): void {
    size();
    if (!S.t0) S.t0 = now;
    const p = S.p, el = (now - S.t0) / 1000;
    if (!poster) S.intro = outExpo(clamp((el - 0.15) / 2.6));
    // Scripted breaks along the scroll, or the visitor's own.
    let outerT = smooth(p, .17, .30) * (1 - smooth(p, .39, .50)), innerT = smooth(p, .49, .59) * (1 - smooth(p, .63, .71));
    if (S.manual) { outerT = S.manual[0] ? 1 : 0; innerT = S.manual[1] ? 1 : 0; }
    const ease = S.manual || now < S.easeUntil ? .055 : .35;
    S.outer += (outerT - S.outer) * ease; S.inner += (innerT - S.inner) * ease;
    S.open += ((S.manual?.[0] && S.manual[1] ? 1 : 0) - S.open) * .05;
    // An attack wave closes in on the layer about to give way.
    const w1 = p > .10 && p < .30 ? lerp(5.5, 2.4, smooth(p, .10, .24)) : 9, w2 = p > .42 && p < .60 ? lerp(3.6, 1.3, smooth(p, .42, .55)) : 9;
    S.rx += (S.tx - S.rx) * .06; S.ry += (S.ty - S.ry) * .06;
    S.push += (S.pushT * (p < .1 || (p > .68 && p < .82) ? 1 : 0) - S.push) * .09;

    const pl = poster ? { x: 0, y: 0, z: 11.3, ry: -.5, rx: .2 } : place(p);
    const hh = Math.tan(camera.fov * Math.PI / 360) * pl.z;
    root.position.set(pl.x * hh * camera.aspect, pl.y * hh, 0);
    const follow = 1 - smooth(p, .82, .9);
    root.rotation.set(pl.rx + S.ry * .10 * follow, pl.ry + S.rx * .16 * follow + (poster ? 0 : Math.sin(el * .25) * .05 * follow), 0);
    camera.position.set(0, 0, pl.z); camera.lookAt(0, 0, 0);
    if (S.px < 50) {
      ndc.set(S.px, S.py); ray.setFromCamera(ndc, camera); root.updateMatrixWorld();
      plane.normal.set(0, 0, 1).transformDirection(root.matrixWorld); plane.constant = -plane.normal.dot(root.position);
      if (ray.ray.intersectPlane(plane, hit)) root.worldToLocal(hit);
    }
    cellsOf.forEach(({ u }, i) => {
      u.uIntro.value = clamp(S.intro * (i ? 1.08 : 1)); u.uBreak.value = i ? S.inner : S.outer; u.uTime.value = poster ? 0 : el;
      u.uWave.value = Math.min(w1, w2); u.uPush.value = S.push; u.uPointer.value.lerp(hit, .16); u.uCalm.value = poster ? 0 : 1;
    });
    coreMat.color.setHex(BRAISE).multiplyScalar(lerp(.2, 1, S.intro));
    light.intensity = (5 + (S.outer + S.inner) * 5 + S.open * 20) * S.intro;
    glow.material.opacity = (.55 + S.open * .45) * S.intro * (1 - smooth(p, .82, .97));
    core.scale.setScalar(lerp(.6, 1, S.intro) + S.open * .16); core.rotation.z = S.open * Math.PI / 3;
    dustPts.rotation.y = el * .008; dustPts.position.z = p * 5;
    renderer.render(scene, camera);
  }

  function loop(now: number): void {
    if (!S.run) return;
    // A device that cannot keep about 25 images a second gets fewer pixels, once.
    if (S.last && S.ratio > 1) {
      S.slow = now - S.last > 40 ? S.slow + 1 : Math.max(0, S.slow - 1);
      if (S.slow > 30) { S.ratio = 1; S.w = 0; }
    }
    S.last = now;
    frame(now);
    S.raf = requestAnimationFrame(loop);
  }

  frame(performance.now());
  return {
    canvas,
    setProgress(p) { S.p = p; },
    setPointer(x, y) { S.px = x; S.py = y; S.tx = clamp(x, -1, 1); S.ty = clamp(-y, -1, 1); S.pushT = 1; },
    leave() { S.pushT = 0; S.tx = S.ty = 0; },
    setBroken(v) { if (!v && S.manual) S.easeUntil = performance.now() + 1500; S.manual = v; },
    setActive(on) {
      if (on === S.run) return;
      S.run = on; S.last = 0;
      if (on) S.raf = requestAnimationFrame(loop);
      else cancelAnimationFrame(S.raf);
    },
    dispose() { S.run = false; cancelAnimationFrame(S.raf); renderer.dispose(); },
  };
}
