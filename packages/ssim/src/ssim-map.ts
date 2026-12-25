/**
 * Fill output buffer with SSIM map as grayscale image
 */
export function fillSsimMap(
	output: Uint8ClampedArray | Uint8Array,
	ssimMap: Float32Array,
	mapWidth: number,
	mapHeight: number,
	imageWidth: number,
	imageHeight: number,
): void {
	// Calculate scaling factors
	const scaleX = imageWidth / mapWidth;
	const scaleY = imageHeight / mapHeight;

	for (let y = 0; y < imageHeight; y++) {
		for (let x = 0; x < imageWidth; x++) {
			// Map output pixel to SSIM map coordinate
			const mapX = Math.min(Math.floor(x / scaleX), mapWidth - 1);
			const mapY = Math.min(Math.floor(y / scaleY), mapHeight - 1);

			const ssimValue = ssimMap[mapY * mapWidth + mapX];

			// Map SSIM (0-1) to grayscale (0-255)
			const gray = Math.floor(Math.max(0, Math.min(1, ssimValue)) * 255);

			const idx = (y * imageWidth + x) * 4;
			output[idx] = gray; // R
			output[idx + 1] = gray; // G
			output[idx + 2] = gray; // B
			output[idx + 3] = 255; // A
		}
	}
}
