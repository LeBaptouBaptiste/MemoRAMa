// Scene three.js de la barrette : carte, puces, contacts dores et courant electrique.
// Construite sans contexte WebGL (testable sous Node) ; le rendu et le halo (bloom) vivent dans
// RamScene.svelte, qui appelle update() a chaque image pendant la cinematique.
import * as THREE from 'three';
import { CELL_COUNT } from './address.ts';
import { random } from './random.ts';
import {
	addressAtX,
	BANK_COUNT,
	bankOf,
	BOARD,
	CHIP,
	chipX,
	fitDistance,
	idlePose,
	PIN_LENGTH,
	PIN_PITCH,
	PIN_Z,
	pinX,
	pointAlong,
	tracePoints,
	tripFrame,
	type Pose,
	type TripFrame,
	type Vec3
} from './scene-layout.ts';

/** Fabrique la texture d'une etiquette de puce (dessinee sur un canvas par le composant). */
export type LabelFactory = (text: string) => THREE.Texture;
/** Zone de l'ecran (px) ou la barrette doit apparaitre au repos. */
export type Slot = { readonly centerX: number; readonly centerY: number; readonly width: number };

const FOV_DEG = 35;
const MARGIN_RATIO = 1.04;
const COLORS = {
	board: 0x2f1866,
	chip: 0x120c22,
	chipLabel: 0x6d5f93,
	pinFilled: 0xd4a72c,
	pinEmpty: 0x3a3018,
	pinCurrent: 0xfff4d6,
	copper: 0x9a6a36,
	gold: 0xffc94a,
	hot: 0xffffff,
	arc: 0xd6e6ff
} as const;
const PIN_HEIGHT = 0.02;
const CURRENT_PIN_LIFT = 0.05;
const TRACE_STEP = 2;
const HEAD_LIGHT_INTENSITY = 2.2;
const CHIP_IDLE_GLOW = 0;
const CHIP_FLASH_GLOW = 1.6;
const SPARK_COUNT = 90;
const SPARK_GRAVITY = -6;
const ARC_COUNT = 4;
const ARC_STEPS = 6;
const ARC_RADIUS = 0.45;
const MAX_FRAME_S = 0.05;

// Le courant dans la piste : une tete tres lumineuse, une trainee qui s'eteint, le cuivre deja
// parcouru qui reste tiede. vUv.x va de 0 a 1 le long de la piste.
const SIGNAL_VERTEX = /* glsl */ `
varying vec2 vUv;
void main() {
	vUv = uv;
	gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;
const SIGNAL_FRAGMENT = /* glsl */ `
uniform float uHead;
uniform float uFade;
uniform vec3 uColor;
uniform vec3 uHot;
varying vec2 vUv;
void main() {
	float d = uHead - vUv.x;
	float head = exp(-abs(d) * 55.0);
	float trail = d > 0.0 ? exp(-d * 5.0) * 0.9 + 0.25 : 0.0;
	vec3 color = mix(uColor, uHot, clamp(head * 1.4, 0.0, 1.0));
	gl_FragColor = vec4(color * (head * 4.0 + trail) * uFade, 1.0);
}`;

type Trip = { readonly start: number; readonly to: number; readonly points: Vec3[] };

const toVector = (v: Vec3) => new THREE.Vector3(v[0], v[1], v[2]);

export class RamScene {
	readonly scene = new THREE.Scene();
	readonly camera = new THREE.PerspectiveCamera(FOV_DEG, 1, 0.1, 200);

	private readonly pins: THREE.InstancedMesh;
	private readonly chips: THREE.Mesh<THREE.BoxGeometry, THREE.MeshStandardMaterial>[] = [];
	private readonly labels: THREE.MeshBasicMaterial[] = [];
	private readonly hitStrip: THREE.Mesh;
	private readonly raycaster = new THREE.Raycaster();
	private readonly signalMaterial: THREE.ShaderMaterial;
	private signal: THREE.Mesh | null = null;
	private readonly head: THREE.Mesh;
	private readonly headLight: THREE.PointLight;
	private readonly arcs: THREE.LineSegments;
	private readonly sparks: THREE.Points<THREE.BufferGeometry, THREE.PointsMaterial>;
	private readonly sparkVelocities = new Float32Array(SPARK_COUNT * 3);
	private sparksFired = false;

	private occupied = new Set<number>();
	private current = 0;
	private trip: Trip | null = null;
	private lastTime = 0;
	private idle: Pose = idlePose(30);
	private view = { width: 1, height: 1, offsetX: 0, offsetY: 0 };

	constructor(makeLabel?: LabelFactory) {
		this.addLights();
		this.scene.add(this.buildBoard(), this.buildTraces());
		this.buildChips(makeLabel);
		this.pins = this.buildPins();
		this.hitStrip = this.buildHitStrip();
		this.signalMaterial = new THREE.ShaderMaterial({
			uniforms: {
				uHead: { value: 0 },
				uFade: { value: 1 },
				uColor: { value: new THREE.Color(COLORS.gold) },
				uHot: { value: new THREE.Color(COLORS.hot) }
			},
			vertexShader: SIGNAL_VERTEX,
			fragmentShader: SIGNAL_FRAGMENT,
			blending: THREE.AdditiveBlending,
			transparent: true,
			depthWrite: false
		});
		this.head = new THREE.Mesh(
			new THREE.SphereGeometry(0.07, 16, 12),
			new THREE.MeshBasicMaterial({ color: COLORS.hot })
		);
		this.headLight = new THREE.PointLight(COLORS.gold, 0, 3.5, 2);
		this.arcs = this.buildArcs();
		this.sparks = this.buildSparks();
		this.scene.add(this.pins, this.hitStrip, this.head, this.headLight, this.arcs, this.sparks);
		this.hideSignal();
		this.scene.updateMatrixWorld();
		this.applyPose(this.idle, 0);
	}

	/** Cadre la barrette au repos dans la zone `slot` d'un ecran de `width` x `height` px. */
	frame(width: number, height: number, slot: Slot): void {
		const aspect = width / height;
		this.camera.aspect = aspect;
		const visibleWidth = (BOARD.width * MARGIN_RATIO * width) / slot.width;
		this.idle = idlePose(fitDistance(visibleWidth, FOV_DEG, aspect));
		this.view = { width, height, offsetX: width / 2 - slot.centerX, offsetY: height / 2 - slot.centerY };
		if (!this.trip) this.applyPose(this.idle, 0);
	}

	/** Met a jour les contacts occupes, le contact courant et la puce allumee. */
	setCells(occupied: readonly number[], current: number): void {
		this.occupied = new Set(occupied);
		this.current = current;
		const color = new THREE.Color();
		const matrix = new THREE.Matrix4();
		for (let address = 0; address < CELL_COUNT; address++) {
			const isCurrent = address === current;
			const lift = isCurrent ? CURRENT_PIN_LIFT : 0;
			matrix.makeTranslation(pinX(address), PIN_HEIGHT / 2 + lift, PIN_Z);
			this.pins.setMatrixAt(address, matrix);
			color.setHex(this.pinColor(address, isCurrent));
			this.pins.setColorAt(address, color);
		}
		this.pins.instanceMatrix.needsUpdate = true;
		if (this.pins.instanceColor) this.pins.instanceColor.needsUpdate = true;
		this.glowChips(0);
	}

	/** Lance la cinematique : le courant part du contact `from` vers la puce de `to`. */
	startTrip(from: number, to: number, now: number): void {
		if (from === to) return;
		this.endTrip();
		const points = tracePoints(from, to);
		this.signal = new THREE.Mesh(this.buildTube(points), this.signalMaterial);
		this.scene.add(this.signal);
		this.trip = { start: now, to, points };
		this.lastTime = now;
		this.sparksFired = false;
	}

	get filming(): boolean {
		return this.trip !== null;
	}

	/** Avance la cinematique a l'instant `now` (ms) ; renvoie false quand elle est finie. */
	update(now: number): boolean {
		const trip = this.trip;
		if (!trip) return false;
		const dt = Math.min(MAX_FRAME_S, (now - this.lastTime) / 1000);
		this.lastTime = now;
		const frame = tripFrame(trip.points, bankOf(trip.to), this.idle, now - trip.start);
		this.applyPose(frame.pose, frame.focus);
		this.updateSignal(frame, pointAlong(trip.points, frame.head));
		this.updateSparks(frame, trip.points[trip.points.length - 1], dt);
		this.glowChips(frame.phase === 'arrive' ? Math.sin(frame.arrival * Math.PI) : 0);
		if (frame.phase === 'done') {
			this.endTrip();
			return false;
		}
		return true;
	}

	/** Case occupee sous le pointeur (coordonnees normalisees de l'ecran, -1 a 1), sinon null. */
	pick(x: number, y: number): number | null {
		this.raycaster.setFromCamera(new THREE.Vector2(x, y), this.camera);
		const hit = this.raycaster.intersectObject(this.hitStrip)[0];
		const address = hit ? addressAtX(hit.point.x) : null;
		return address !== null && this.occupied.has(address) ? address : null;
	}

	dispose(): void {
		this.endTrip();
		this.scene.traverse((object) => {
			if (object instanceof THREE.Mesh || object instanceof THREE.Points || object instanceof THREE.LineSegments) {
				object.geometry.dispose();
				const materials: THREE.Material[] = Array.isArray(object.material) ? object.material : [object.material];
				for (const material of materials) {
					if (material instanceof THREE.MeshBasicMaterial) material.map?.dispose();
					material.dispose();
				}
			}
		});
		this.signalMaterial.dispose();
	}

	private pinColor(address: number, isCurrent: boolean): number {
		if (isCurrent) return COLORS.pinCurrent;
		return this.occupied.has(address) ? COLORS.pinFilled : COLORS.pinEmpty;
	}

	private applyPose(pose: Pose, focus: number): void {
		const { width, height, offsetX, offsetY } = this.view;
		// Au repos, la barrette se cale dans sa zone ; en plan rapproche, l'action passe au centre
		this.camera.setViewOffset(width, height, offsetX * (1 - focus), offsetY * (1 - focus), width, height);
		this.camera.position.set(...pose.position);
		this.camera.lookAt(toVector(pose.target));
		this.camera.updateProjectionMatrix();
		this.camera.updateMatrixWorld();
	}

	private updateSignal(frame: TripFrame, headPoint: Vec3): void {
		const uniforms = this.signalMaterial.uniforms;
		uniforms.uHead.value = frame.head;
		// La piste reste tiede apres le passage du courant, puis s'eteint pendant le recul
		uniforms.uFade.value = frame.phase === 'back' ? frame.focus * 0.6 : 1;
		const live = frame.phase === 'dive' || frame.phase === 'travel';
		const charge = frame.phase === 'dive' ? frame.focus : 1;
		this.head.visible = live;
		this.head.position.set(...headPoint);
		this.head.scale.setScalar(charge);
		this.headLight.position.set(headPoint[0], headPoint[1] + 0.25, headPoint[2]);
		this.headLight.intensity = live ? HEAD_LIGHT_INTENSITY * charge : 0;
		this.arcs.visible = frame.phase === 'travel';
		if (this.arcs.visible) this.crackle(headPoint);
	}

	/** Petits arcs electriques qui crepitent autour de la tete du courant. */
	private crackle(center: Vec3): void {
		const positions = this.arcs.geometry.getAttribute('position') as THREE.BufferAttribute;
		let index = 0;
		for (let arc = 0; arc < ARC_COUNT; arc++) {
			const angle = random() * Math.PI * 2;
			const reach = ARC_RADIUS * (0.4 + random() * 0.6);
			let previous: Vec3 = center;
			for (let step = 1; step <= ARC_STEPS; step++) {
				const t = step / ARC_STEPS;
				const jitter = (random() - 0.5) * 0.12;
				const next: Vec3 = [
					center[0] + Math.cos(angle) * reach * t + jitter,
					center[1] + (random() * 0.15 + 0.02) * Math.sin(t * Math.PI),
					center[2] + Math.sin(angle) * reach * t - jitter
				];
				positions.setXYZ(index++, ...previous);
				positions.setXYZ(index++, ...next);
				previous = next;
			}
		}
		positions.needsUpdate = true;
	}

	/** Gerbe d'etincelles quand le courant entre dans la puce. */
	private updateSparks(frame: TripFrame, origin: Vec3, dt: number): void {
		const material = this.sparks.material;
		const arrived = frame.phase === 'arrive' || frame.phase === 'back';
		this.sparks.visible = arrived;
		if (!arrived) return;
		const positions = this.sparks.geometry.getAttribute('position') as THREE.BufferAttribute;
		const v = this.sparkVelocities;
		if (!this.sparksFired) {
			this.sparksFired = true;
			for (let i = 0; i < SPARK_COUNT; i++) {
				const angle = random() * Math.PI * 2;
				const speed = 1 + random() * 2.5;
				v.set([Math.cos(angle) * speed * 0.6, 1.5 + random() * 2.5, Math.sin(angle) * speed * 0.6], i * 3);
				positions.setXYZ(i, ...origin);
			}
		}
		for (let i = 0; i < SPARK_COUNT; i++) {
			v[i * 3 + 1] += SPARK_GRAVITY * dt;
			positions.setXYZ(
				i,
				positions.getX(i) + v[i * 3] * dt,
				Math.max(0, positions.getY(i) + v[i * 3 + 1] * dt),
				positions.getZ(i) + v[i * 3 + 2] * dt
			);
		}
		positions.needsUpdate = true;
		material.opacity = frame.phase === 'arrive' ? 1 - frame.arrival * 0.5 : 0.5 * frame.focus;
	}

	private glowChips(flash: number): void {
		const lit = bankOf(this.current);
		const target = this.trip ? bankOf(this.trip.to) : lit;
		this.chips.forEach((chip, bank) => {
			const base = bank === lit ? CHIP_IDLE_GLOW : 0;
			chip.material.emissiveIntensity = base + (bank === target ? flash * CHIP_FLASH_GLOW : 0);
			this.labels[bank]?.color.setHex(bank === lit ? COLORS.gold : COLORS.chipLabel);
		});
	}

	private endTrip(): void {
		if (this.signal) {
			this.scene.remove(this.signal);
			this.signal.geometry.dispose();
			this.signal = null;
		}
		this.trip = null;
		this.hideSignal();
		this.applyPose(this.idle, 0);
		this.glowChips(0);
	}

	private hideSignal(): void {
		this.head.visible = false;
		this.headLight.intensity = 0;
		this.arcs.visible = false;
		this.sparks.visible = false;
	}

	private addLights(): void {
		const key = new THREE.DirectionalLight(0xffffff, 1.6);
		key.position.set(-6, 12, 8);
		const rim = new THREE.DirectionalLight(0xb99dff, 0.8);
		rim.position.set(8, 4, -10);
		this.scene.add(new THREE.AmbientLight(0x8a7ab8, 0.35), key, rim);
	}

	private buildBoard(): THREE.Mesh {
		const board = new THREE.Mesh(
			new THREE.BoxGeometry(BOARD.width, BOARD.thickness, BOARD.depth),
			new THREE.MeshStandardMaterial({ color: COLORS.board, roughness: 0.65, metalness: 0.1 })
		);
		board.position.y = -BOARD.thickness / 2;
		return board;
	}

	/** Pistes de cuivre decoratives : de chaque contact vers sa puce. */
	private buildTraces(): THREE.LineSegments {
		const vertices: number[] = [];
		const chipFront = CHIP.z + CHIP.depth / 2;
		for (let address = 0; address < CELL_COUNT; address += TRACE_STEP) {
			const x = pinX(address);
			const center = chipX(bankOf(address));
			const kink = chipFront + 0.5;
			vertices.push(x, 0.004, PIN_Z - PIN_LENGTH / 2, x, 0.004, kink);
			vertices.push(x, 0.004, kink, center + (x - center) * 0.7, 0.004, chipFront);
		}
		const geometry = new THREE.BufferGeometry();
		geometry.setAttribute('position', new THREE.Float32BufferAttribute(vertices, 3));
		return new THREE.LineSegments(
			geometry,
			new THREE.LineBasicMaterial({ color: COLORS.copper, transparent: true, opacity: 0.45 })
		);
	}

	private buildChips(makeLabel?: LabelFactory): void {
		const geometry = new THREE.BoxGeometry(CHIP.width, CHIP.height, CHIP.depth);
		for (let bank = 0; bank < BANK_COUNT; bank++) {
			const chip = new THREE.Mesh(
				geometry,
				new THREE.MeshStandardMaterial({
					color: COLORS.chip,
					roughness: 0.45,
					metalness: 0.3,
					emissive: COLORS.gold,
					emissiveIntensity: 0
				})
			);
			chip.position.set(chipX(bank), CHIP.height / 2, CHIP.z);
			this.chips.push(chip);
			this.scene.add(chip);
			if (makeLabel) this.addLabel(chip, makeLabel(`0x${(bank * 32).toString(16).toUpperCase().padStart(2, '0')}`));
		}
	}

	private addLabel(chip: THREE.Mesh, texture: THREE.Texture): void {
		const material = new THREE.MeshBasicMaterial({ map: texture, transparent: true, color: COLORS.chipLabel });
		const label = new THREE.Mesh(new THREE.PlaneGeometry(1.6, 0.5), material);
		label.rotation.x = -Math.PI / 2;
		label.position.y = CHIP.height / 2 + 0.002;
		chip.add(label);
		this.labels.push(material);
	}

	private buildPins(): THREE.InstancedMesh {
		const pins = new THREE.InstancedMesh(
			new THREE.BoxGeometry(PIN_PITCH * 0.72, PIN_HEIGHT, PIN_LENGTH),
			new THREE.MeshStandardMaterial({ color: 0xffffff, metalness: 1, roughness: 0.28 }),
			CELL_COUNT
		);
		pins.setColorAt(0, new THREE.Color(COLORS.pinEmpty));
		return pins;
	}

	/** Bande invisible au-dessus des contacts : cible du pointeur, bien plus large qu'un contact. */
	private buildHitStrip(): THREE.Mesh {
		const strip = new THREE.Mesh(
			new THREE.PlaneGeometry(BOARD.width, PIN_LENGTH + 0.8),
			new THREE.MeshBasicMaterial({ visible: false })
		);
		strip.rotation.x = -Math.PI / 2;
		strip.position.set(0, 0.03, PIN_Z);
		return strip;
	}

	private buildTube(points: readonly Vec3[]): THREE.TubeGeometry {
		const path = new THREE.CurvePath<THREE.Vector3>();
		for (let i = 1; i < points.length; i++) {
			const from = toVector(points[i - 1]);
			const to = toVector(points[i]);
			if (from.distanceTo(to) > 1e-4) path.add(new THREE.LineCurve3(from, to));
		}
		return new THREE.TubeGeometry(path, 400, 0.035, 8, false);
	}

	private buildArcs(): THREE.LineSegments {
		const geometry = new THREE.BufferGeometry();
		geometry.setAttribute('position', new THREE.Float32BufferAttribute(new Float32Array(ARC_COUNT * ARC_STEPS * 6), 3));
		return new THREE.LineSegments(
			geometry,
			new THREE.LineBasicMaterial({ color: COLORS.arc, blending: THREE.AdditiveBlending, transparent: true })
		);
	}

	private buildSparks(): THREE.Points<THREE.BufferGeometry, THREE.PointsMaterial> {
		const geometry = new THREE.BufferGeometry();
		geometry.setAttribute('position', new THREE.Float32BufferAttribute(new Float32Array(SPARK_COUNT * 3), 3));
		return new THREE.Points(
			geometry,
			new THREE.PointsMaterial({
				color: COLORS.gold,
				size: 0.07,
				blending: THREE.AdditiveBlending,
				transparent: true,
				depthWrite: false
			})
		);
	}
}
