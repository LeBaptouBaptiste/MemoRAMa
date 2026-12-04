import * as THREE from 'three';
import { describe, expect, it } from 'vitest';
import { RamScene } from './ram-scene';
import { TRIP_MS, TRIP_TOTAL_MS } from './scene-layout';

const SCREEN = { width: 1600, height: 900 };
const SLOT = { centerX: 800, centerY: 450, width: 1200 };

function makeScene() {
	const scene = new RamScene(() => new THREE.Texture());
	scene.frame(SCREEN.width, SCREEN.height, SLOT);
	scene.setCells([0x00, 0x01, 0x02, 0xe7], 0x01);
	scene.camera.updateMatrixWorld();
	return scene;
}

/** Point de l'ecran (coordonnees normalisees) ou s'affiche un point du monde. */
function project(scene: RamScene, point: THREE.Vector3) {
	scene.camera.updateMatrixWorld();
	const ndc = point.clone().project(scene.camera);
	return { x: ndc.x, y: ndc.y };
}

const findByType = <T extends THREE.Object3D>(scene: RamScene, type: new (...args: never[]) => T) => {
	const found: T[] = [];
	scene.scene.traverse((object) => {
		if (object instanceof type) found.push(object);
	});
	return found;
};

describe('RamScene', () => {
	it('builds a board, 8 labelled chips and 256 pins', () => {
		const scene = makeScene();
		const pins = findByType(scene, THREE.InstancedMesh)[0];
		expect(pins.count).toBe(256);
		let planes = 0;
		scene.scene.traverse((object) => {
			if (object instanceof THREE.Mesh && object.geometry instanceof THREE.PlaneGeometry) planes++;
		});
		// 8 etiquettes de puce + la bande invisible qui capte le pointeur
		expect(planes).toBe(9);
	});

	it('frames the module at rest and picks only occupied pins', () => {
		const scene = makeScene();
		const pins = findByType(scene, THREE.InstancedMesh)[0];
		const pinAt = (address: number) => {
			const matrix = new THREE.Matrix4();
			pins.getMatrixAt(address, matrix);
			return new THREE.Vector3().setFromMatrixPosition(matrix);
		};
		const onFilled = project(scene, pinAt(0xe7));
		expect(scene.pick(onFilled.x, onFilled.y)).toBe(0xe7);
		const onEmpty = project(scene, pinAt(0x80));
		expect(scene.pick(onEmpty.x, onEmpty.y)).toBeNull();
		expect(scene.pick(0, 0.95)).toBeNull();
	});

	it('raises the current pin above the others', () => {
		const scene = makeScene();
		const pins = findByType(scene, THREE.InstancedMesh)[0];
		const height = (address: number) => {
			const matrix = new THREE.Matrix4();
			pins.getMatrixAt(address, matrix);
			return new THREE.Vector3().setFromMatrixPosition(matrix).y;
		};
		expect(height(0x01)).toBeGreaterThan(height(0x00));
	});

	it('plays the whole trip: dive, current, sparks, then back at rest', () => {
		const scene = makeScene();
		const rest = scene.camera.position.clone();
		scene.startTrip(0x01, 0xe7, 0);
		expect(scene.filming).toBe(true);

		expect(scene.update(TRIP_MS.dive / 2)).toBe(true);
		const middle = TRIP_MS.dive + TRIP_MS.travel / 2;
		expect(scene.update(middle)).toBe(true);
		expect(scene.camera.position.distanceTo(rest)).toBeGreaterThan(1);
		const lights = findByType(scene, THREE.PointLight);
		expect(lights[0].intensity).toBeGreaterThan(0);

		const arrival = TRIP_MS.dive + TRIP_MS.travel + TRIP_MS.arrive / 2;
		expect(scene.update(arrival - 20)).toBe(true);
		expect(scene.update(arrival)).toBe(true);
		const sparks = findByType(scene, THREE.Points)[0];
		expect(sparks.visible).toBe(true);
		expect(scene.update(TRIP_TOTAL_MS - 100)).toBe(true);

		expect(scene.update(TRIP_TOTAL_MS + 1)).toBe(false);
		expect(scene.filming).toBe(false);
		expect(scene.camera.position.distanceTo(rest)).toBeLessThan(1e-6);
		expect(sparks.visible).toBe(false);
	});

	it('ignores a trip to the same cell and updates nothing when idle', () => {
		const scene = makeScene();
		scene.startTrip(0x02, 0x02, 0);
		expect(scene.filming).toBe(false);
		expect(scene.update(100)).toBe(false);
	});

	it('restarts cleanly when a new trip interrupts the current one', () => {
		const scene = makeScene();
		scene.startTrip(0x00, 0x02, 0);
		scene.update(TRIP_MS.dive + 10);
		scene.startTrip(0x02, 0xe7, 900);
		expect(scene.update(900 + TRIP_TOTAL_MS + 1)).toBe(false);
	});

	it('releases its GPU resources', () => {
		const scene = makeScene();
		scene.startTrip(0x00, 0xe7, 0);
		expect(() => scene.dispose()).not.toThrow();
	});
});
