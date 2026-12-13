/**
 * Home page scene: a hexagonal vault door built from code (no model file, no decoder, no
 * WebAssembly). Two hexagonal rings, the classical layer and the post-quantum layer, echo
 * the logo; their openings are placed like the logo's (outer ring: right side, inner ring:
 * left side) and stay offset at every step. Scrolling closes the door, tightens the rings,
 * engages the bolts and takes the braise core from "open" to "sealed".
 *
 * The scene is decorative (aria-hidden); the page carries its text equivalent. It renders
 * only when something changes: no loop runs while nothing moves.
 */
import {
  ACESFilmicToneMapping, AmbientLight, BoxGeometry, BufferGeometry, Color, CylinderGeometry,
  DirectionalLight, ExtrudeGeometry, Group, Mesh, MeshPhysicalMaterial, MeshStandardMaterial,
  PerspectiveCamera, PMREMGenerator, PointLight, Scene, Shape, SRGBColorSpace, Vector2,
  WebGLRenderer,
} from 'three';
import { RoomEnvironment } from 'three/examples/jsm/environments/RoomEnvironment.js';

export interface VaultScene {
  setProgress(p: number): void;
  setTilt(x: number, y: number): void;
  resize(): void;
  setActive(active: boolean): void;
  dispose(): void;
  readonly canvas: HTMLCanvasElement;
}

// Brand colours (brand/tokens.css).
const FONTE = 0x1b2023;
const ARDOISE = 0x30373c;
const ACIER = 0x5c6870;
const BRUME = 0xa9b4ba;
const GIVRE = 0xf5f7f8;
const BRAISE = 0xef753c;

const clamp01 = (x: number) => Math.min(1, Math.max(0, x));
/** Maps p from [a, b] to [0, 1]. */
const span = (p: number, a: number, b: number) => clamp01((p - a) / (b - a));
/** Ease-out matching --hz-ease-out's character (strong deceleration). */
const easeOut = (t: number) => 1 - (1 - t) ** 4;
const easeInOut = (t: number) => (t < 0.5 ? 8 * t ** 4 : 1 - (-2 * t + 2) ** 4 / 2);
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

/**
 * Point on a pointy-top unit hexagon at perimeter fraction t in [0, 1), starting at the top
 * vertex and going clockwise as seen by the viewer (like the logo path in SVG space).
 */
function hexPoint(t: number, r: number): Vector2 {
  const u = ((t % 1) + 1) % 1;
  const side = Math.floor(u * 6);
  const f = u * 6 - side;
  const a0 = Math.PI / 2 - (side * Math.PI) / 3;
  const a1 = Math.PI / 2 - ((side + 1) * Math.PI) / 3;
  const x = lerp(Math.cos(a0), Math.cos(a1), f) * r;
  const y = lerp(Math.sin(a0), Math.sin(a1), f) * r;
  return new Vector2(x, y);
}

/** A hexagonal band from perimeter fraction `from` to `to` (to > from), between two radii. */
function hexBandShape(rIn: number, rOut: number, from: number, to: number): Shape {
  const pts: number[] = [from];
  for (let k = 0; k <= 12; k++) {
    const c = k / 6; // corners over two turns, to cover a band that wraps past the top
    if (c > from && c < to) pts.push(c);
  }
  pts.push(to);
  pts.sort((a, b) => a - b);
  const outer = pts.map((t) => hexPoint(t, rOut));
  const inner = pts.map((t) => hexPoint(t, rIn)).reverse();
  return new Shape([...outer, ...inner]);
}

function hexShape(r: number): Shape {
  return new Shape([0, 1, 2, 3, 4, 5].map((k) => hexPoint(k / 6, r)));
}

/** Closed hexagonal ring (outer hexagon with a hexagonal hole). */
function hexRingShape(rIn: number, rOut: number): Shape {
  const s = hexShape(rOut);
  const hole = new Shape([0, 1, 2, 3, 4, 5].map((k) => hexPoint(k / 6, rIn)).reverse());
  s.holes.push(hole);
  return s;
}

export function createVaultScene(container: HTMLElement): VaultScene {
  const canvas = document.createElement('canvas');
  canvas.setAttribute('aria-hidden', 'true');
  canvas.className = 'scene-3d-canvas';
  container.appendChild(canvas);

  const renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: 'high-performance' });
  renderer.outputColorSpace = SRGBColorSpace;
  renderer.toneMapping = ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.05;
  renderer.setClearColor(0x000000, 0);

  const scene = new Scene();
  const pmrem = new PMREMGenerator(renderer);
  const envTexture = pmrem.fromScene(new RoomEnvironment(), 0.04).texture;
  scene.environment = envTexture;

  const camera = new PerspectiveCamera(30, 1, 0.1, 100);
  camera.position.set(1.2, 0.5, 17.5);
  camera.lookAt(0, 0, 0);

  // Lights: a cool key (Glacier-tinted), a soft fill, and the braise core light.
  scene.add(new AmbientLight(0xffffff, 0.15));
  const key = new DirectionalLight(0xdfe9ee, 1.6);
  key.position.set(4, 6, 8);
  scene.add(key);
  const rim = new DirectionalLight(0x8fb3c2, 1.1);
  rim.position.set(-6, -2, -3);
  scene.add(rim);
  const coreLight = new PointLight(BRAISE, 9, 7, 2);
  coreLight.position.set(0, 0, 2.2);
  scene.add(coreLight);

  // Materials: dark metal, brushed steel, satin rings, emissive braise.
  const matFrame = new MeshStandardMaterial({ color: ARDOISE, metalness: 0.85, roughness: 0.42 });
  const matDoor = new MeshPhysicalMaterial({ color: FONTE, metalness: 0.9, roughness: 0.34, clearcoat: 0.4, clearcoatRoughness: 0.35 });
  const matRingOuter = new MeshStandardMaterial({ color: GIVRE, metalness: 0.95, roughness: 0.22 });
  const matRingInner = new MeshStandardMaterial({ color: BRUME, metalness: 0.95, roughness: 0.3 });
  const matBolt = new MeshStandardMaterial({ color: ACIER, metalness: 1, roughness: 0.25 });
  const matCore = new MeshStandardMaterial({ color: 0x3a1608, emissive: new Color(BRAISE), emissiveIntensity: 1, metalness: 0, roughness: 0.6, toneMapped: false });

  const root = new Group();
  scene.add(root);

  // Fixed frame: a thick hexagonal band around the door.
  const frameGeo = new ExtrudeGeometry(hexRingShape(3.22, 3.75), {
    depth: 0.9, bevelEnabled: true, bevelThickness: 0.06, bevelSize: 0.05, bevelSegments: 3,
  });
  frameGeo.translate(0, 0, -0.75);
  const frame = new Mesh(frameGeo, matFrame);
  root.add(frame);

  // Door, hinged on its left edge.
  const hinge = new Group();
  hinge.position.set(-3.1, 0, 0);
  root.add(hinge);
  const door = new Group();
  door.position.set(3.1, 0, 0);
  hinge.add(door);

  const plateGeo = new ExtrudeGeometry(hexShape(3.12), {
    depth: 0.42, bevelEnabled: true, bevelThickness: 0.08, bevelSize: 0.08, bevelSegments: 4,
  });
  plateGeo.translate(0, 0, -0.42);
  door.add(new Mesh(plateGeo, matDoor));

  // Recessed inner plate for depth.
  const innerPlateGeo = new ExtrudeGeometry(hexShape(2.55), { depth: 0.06, bevelEnabled: true, bevelThickness: 0.03, bevelSize: 0.03, bevelSegments: 2 });
  innerPlateGeo.translate(0, 0, 0.0);
  door.add(new Mesh(innerPlateGeo, matFrame));

  // Two rings: geometry rebuilt only when the opening changes.
  const ringOuter = new Mesh(new BufferGeometry(), matRingOuter);
  const ringInner = new Mesh(new BufferGeometry(), matRingInner);
  door.add(ringOuter, ringInner);
  const ringExtrude = { depth: 0.22, bevelEnabled: true, bevelThickness: 0.04, bevelSize: 0.035, bevelSegments: 3 };
  // Logo openings: outer 34.5→46.5 of 162 (right side), inner 71.5→81.5 of 102 (left side).
  const OUTER_GAP = { center: (34.5 + 46.5) / 2 / 162, closed: 12 / 162, open: 0.2 };
  const INNER_GAP = { center: (71.5 + 81.5) / 2 / 102, closed: 10 / 102, open: 0.22 };
  let lastGapKey = '';
  function buildRings(t: number): void {
    const go = lerp(OUTER_GAP.open, OUTER_GAP.closed, t);
    const gi = lerp(INNER_GAP.open, INNER_GAP.closed, t);
    const keyStr = `${go.toFixed(3)}|${gi.toFixed(3)}`;
    if (keyStr === lastGapKey) return;
    lastGapKey = keyStr;
    const og = new ExtrudeGeometry(hexBandShape(1.92, 2.3, OUTER_GAP.center + go / 2, OUTER_GAP.center - go / 2 + 1), ringExtrude);
    const ig = new ExtrudeGeometry(hexBandShape(1.08, 1.46, INNER_GAP.center + gi / 2, INNER_GAP.center - gi / 2 + 1), ringExtrude);
    ringOuter.geometry.dispose();
    ringInner.geometry.dispose();
    ringOuter.geometry = og;
    ringInner.geometry = ig;
  }

  // Braise core (hexagon, like the logo's centre).
  const coreGeo = new ExtrudeGeometry(hexShape(0.62), { depth: 0.3, bevelEnabled: true, bevelThickness: 0.06, bevelSize: 0.05, bevelSegments: 3 });
  const core = new Mesh(coreGeo, matCore);
  door.add(core);

  // Bolts: one per side, sliding out of the door edge into the frame.
  const bolts: Mesh[] = [];
  const boltGeo = new CylinderGeometry(0.16, 0.16, 0.6, 24);
  boltGeo.rotateZ(Math.PI / 2);
  for (let k = 0; k < 6; k++) {
    const a = Math.PI / 2 - (k * Math.PI) / 3 - Math.PI / 6; // middle of each side
    const b = new Mesh(boltGeo, matBolt);
    b.rotation.z = a;
    b.userData['angle'] = a;
    bolts.push(b);
    door.add(b);
  }
  // Small handle wheel spokes on the door (decor), behind the rings.
  const spokeGeo = new BoxGeometry(0.06, 4.4, 0.05);
  for (let k = 0; k < 3; k++) {
    const s = new Mesh(spokeGeo, matFrame);
    s.rotation.z = (k * Math.PI) / 3;
    s.position.z = 0.07;
    door.add(s);
  }

  // State.
  let progress = 0;
  let shown = -1; // intro animation 0 → 1, then idle
  let introStart = 0;
  const tilt = { x: 0, y: 0, tx: 0, ty: 0 };
  let active = true;
  let raf = 0;

  function apply(p: number): void {
    const intro = shown < 0 ? 0 : easeOut(clamp01(shown));
    const pDoor = easeInOut(span(p, 0, 0.45));
    const pRings = easeInOut(span(p, 0.3, 0.65));
    const pBolts = easeOut(span(p, 0.55, 0.85));
    const pSeal = easeInOut(span(p, 0.8, 1));

    hinge.rotation.y = lerp(-0.62, 0, pDoor);
    buildRings(pRings);
    ringOuter.position.z = lerp(0.65, 0.12, pRings) * lerp(1.4, 1, intro);
    ringInner.position.z = lerp(1.05, 0.16, pRings) * lerp(1.4, 1, intro);
    core.position.z = lerp(0.55, 0.12, pSeal);
    for (const b of bolts) {
      const a = b.userData['angle'] as number;
      const r = lerp(2.3, 2.92, pBolts);
      b.position.set(Math.cos(a) * r, Math.sin(a) * r, -0.2);
    }
    matCore.emissiveIntensity = lerp(1.1, 0.92, pSeal) * lerp(0.2, 1, intro);
    coreLight.intensity = lerp(10, 3, pSeal) * intro;

    root.rotation.y = -0.18 + tilt.x * 0.22 + lerp(-0.35, 0, intro);
    root.rotation.x = 0.04 + tilt.y * 0.12;
    root.scale.setScalar(lerp(0.92, 1, intro));
  }

  function frameStep(now: number): void {
    raf = 0;
    let moving = false;
    if (shown >= 0 && shown < 1) {
      if (!introStart) introStart = now;
      shown = clamp01((now - introStart) / 1800);
      moving = shown < 1;
    }
    tilt.x += (tilt.tx - tilt.x) * 0.08;
    tilt.y += (tilt.ty - tilt.y) * 0.08;
    if (Math.abs(tilt.tx - tilt.x) > 0.0005 || Math.abs(tilt.ty - tilt.y) > 0.0005) moving = true;
    apply(progress);
    renderer.render(scene, camera);
    if (moving && active) schedule();
  }
  function schedule(): void {
    if (!raf && active) raf = requestAnimationFrame(frameStep);
  }

  function resize(): void {
    const w = container.clientWidth || 1;
    const h = container.clientHeight || 1;
    const dpr = Math.min(window.devicePixelRatio || 1, w < 700 ? 1.5 : 2);
    renderer.setPixelRatio(dpr);
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    // Keep the whole door in view on narrow screens.
    camera.position.z = w / h < 0.9 ? 21 : 17.5;
    camera.updateProjectionMatrix();
    schedule();
  }

  resize();
  shown = 0;
  schedule();

  return {
    canvas,
    setProgress(p: number) {
      const v = clamp01(p);
      if (v !== progress) {
        progress = v;
        schedule();
      }
    },
    setTilt(x: number, y: number) {
      tilt.tx = Math.max(-1, Math.min(1, x));
      tilt.ty = Math.max(-1, Math.min(1, y));
      schedule();
    },
    resize,
    setActive(a: boolean) {
      active = a;
      if (a) schedule();
      else if (raf) {
        cancelAnimationFrame(raf);
        raf = 0;
      }
    },
    dispose() {
      if (raf) cancelAnimationFrame(raf);
      scene.traverse((o) => {
        if (o instanceof Mesh) o.geometry.dispose();
      });
      for (const m of [matFrame, matDoor, matRingOuter, matRingInner, matBolt, matCore]) m.dispose();
      envTexture.dispose();
      pmrem.dispose();
      renderer.dispose();
      canvas.remove();
    },
  };
}
