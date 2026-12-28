import type { Buffer } from "node:buffer";
import { existsSync, unlinkSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";
import { type RunComparisonResult, runComparison } from "./comparators";
import { isSsimMethod } from "./comparators/ssim";
import {
	ensureDir,
	fileExists,
	isFilePath,
	isImageData,
	isRawPngBuffer,
	loadPNG,
	normalizeImageInput,
	savePNG,
	saveRawPNGBuffer,
} from "./image-io";
import { formatMessage } from "./reporter";
import type {
	ComparisonResult,
	ImageData,
	ImageInput,
	MatcherOptions,
	TestContext,
} from "./types";
import {
	compareInWorker,
	loadPNGInWorker,
	normalizeInWorker,
} from "./worker-pool";

/**
 * Generate snapshot identifier from test context
 */
function generateSnapshotIdentifier(testContext: TestContext): string {
	// Sanitize test name for use in filename
	const sanitized = testContext.testName
		.replace(/[^a-zA-Z0-9-_\s]/g, "")
		.replace(/\s+/g, "-")
		.toLowerCase();

	return sanitized || "snapshot";
}

/**
 * Get snapshot paths for a test
 */
function getSnapshotPaths(
	testContext: TestContext,
	options: MatcherOptions,
): {
	snapshotDir: string;
	baselinePath: string;
	receivedPath: string;
	diffPath: string;
} {
	const testDir = dirname(testContext.testPath);
	const snapshotsDir = options.snapshotsDir ?? "__snapshots__";

	// If snapshotsDir is absolute, use it directly; otherwise join with testDir
	const snapshotDir = isAbsolute(snapshotsDir)
		? snapshotsDir
		: join(testDir, snapshotsDir);

	const identifier =
		options.snapshotIdentifier ?? generateSnapshotIdentifier(testContext);

	return {
		snapshotDir,
		baselinePath: join(snapshotDir, `${identifier}.png`),
		receivedPath: join(snapshotDir, `${identifier}.received.png`),
		diffPath: join(snapshotDir, `${identifier}.diff.png`),
	};
}

/**
 * Check if comparison passes based on threshold
 */
function checkThreshold(
	method: MatcherOptions["method"],
	result: {
		diffCount?: number;
		diffPercentage?: number;
		score?: number;
	},
	options: MatcherOptions,
): boolean {
	const threshold = options.failureThreshold ?? 0;
	const thresholdType = options.failureThresholdType ?? "pixel";

	// For SSIM variants: score of 1 = identical, lower = different
	if (isSsimMethod(method)) {
		const similarity = result.score ?? 0;
		if (thresholdType === "percent") {
			// Convert to percentage difference: 1 - score
			const diffPercent = (1 - similarity) * 100;
			return diffPercent <= threshold;
		}
		// For pixel threshold with SSIM, we can't directly compare
		// Use a simple check: pass if score is above (1 - threshold/100)
		return similarity >= 1 - threshold / 100;
	}

	// For GMSD: score of 0 = identical, higher = different
	if (method === "gmsd") {
		const gmsdScore = result.score ?? 0;
		if (thresholdType === "percent") {
			// GMSD typically ranges 0-0.35, scale to percentage
			const diffPercent = gmsdScore * 100;
			return diffPercent <= threshold;
		}
		// For pixel threshold, use score directly
		return gmsdScore <= threshold / 100;
	}

	// For pixel-based methods (core-native, core)
	if (thresholdType === "percent") {
		return (result.diffPercentage ?? 0) <= threshold;
	}
	return (result.diffCount ?? 0) <= threshold;
}

/**
 * Main snapshot comparison function
 */
export async function getOrCreateSnapshot(
	received: ImageInput,
	options: MatcherOptions,
	testContext: TestContext,
): Promise<ComparisonResult> {
	const paths = getSnapshotPaths(testContext, options);
	const { snapshotDir, baselinePath, receivedPath, diffPath } = paths;

	// Track if input is a raw PNG buffer for fast path on first run
	const isRawPng = isRawPngBuffer(received);
	const rawPngBuffer = isRawPng ? (received as Buffer | Uint8Array) : null;

	// Use worker by default for better performance
	const useWorker = options.runInWorker !== false;

	// Helper functions that use worker or main thread based on option
	const normalize = useWorker ? normalizeInWorker : normalizeImageInput;
	const loadImage = useWorker ? loadPNGInWorker : loadPNG;
	const compare = useWorker
		? (r: ImageData, b: ImageInput, diffPath?: string) =>
				compareInWorker(r, b, options.method, options, diffPath)
		: (r: ImageData, b: ImageInput, diffPath?: string) =>
				runComparison(r, b, options.method, options, diffPath);

	// Ensure snapshot directory exists
	ensureDir(snapshotDir);

	// Check if baseline exists
	const baselineExists = fileExists(baselinePath);

	// Determine update mode
	const updateMode =
		options.updateSnapshots === true
			? "all"
			: options.updateSnapshots === false ||
					options.updateSnapshots === undefined
				? "new"
				: options.updateSnapshots;

	// A raw PNG buffer is written as is, with no decode and encode.
	const saveReceived = async (path: string): Promise<void> => {
		if (rawPngBuffer) {
			saveRawPNGBuffer(path, rawPngBuffer);
			return;
		}
		const image = isFilePath(received)
			? await loadImage(received)
			: isImageData(received)
				? received
				: await normalize(received);
		await savePNG(path, image.data, image.width, image.height);
	};

	// Remove the received and diff files that an earlier failure left
	const removeFailureFiles = (): void => {
		if (existsSync(receivedPath)) unlinkSync(receivedPath);
		if (existsSync(diffPath)) unlinkSync(diffPath);
	};

	const report = (
		pass: boolean,
		snapshotCreated: boolean,
		result?: RunComparisonResult,
	): string =>
		formatMessage({
			pass,
			method: options.method,
			snapshotCreated,
			baselinePath,
			receivedPath,
			diffPath,
			diffCount: result?.diffCount,
			diffPercentage: result?.diffPercentage,
			score: result?.score,
			threshold: options.failureThreshold ?? 0,
			thresholdType: options.failureThresholdType ?? "pixel",
			updateCommand: options.updateCommand,
		});

	const writtenBaseline = (
		snapshotStatus: "added" | "updated",
	): ComparisonResult => ({
		pass: true,
		message: report(true, true),
		baselinePath,
		snapshotStatus,
	});

	// Create new snapshot if baseline doesn't exist and mode allows
	const shouldCreateNew =
		!baselineExists &&
		updateMode !== "none" &&
		(updateMode === "new" || updateMode === "all");

	if (shouldCreateNew) {
		await saveReceived(baselinePath);
		return writtenBaseline("added");
	}

	// core-native reads the input as given; the other methods need decoded pixels.
	let result: RunComparisonResult;
	let normalizedReceived: ImageInput;

	if (options.method === "core-native") {
		result = await runComparison(
			received,
			baselinePath,
			options.method,
			options,
			diffPath,
		);
		normalizedReceived = received;
	} else {
		// Normalize received for comparison (deferred until needed)
		normalizedReceived = isRawPng ? await normalize(received) : received;

		// Run comparison (in worker or main thread based on option)
		result = await compare(
			isImageData(normalizedReceived)
				? normalizedReceived
				: await normalize(normalizedReceived),
			baselinePath,
			diffPath,
		);
	}

	// Check if it passes threshold
	const pass = checkThreshold(options.method, result, options);

	if (pass) {
		removeFailureFiles();

		return {
			pass: true,
			message: report(true, false, result),
			diffCount: result.diffCount,
			diffPercentage: result.diffPercentage,
			score: result.score,
			baselinePath,
			snapshotStatus: "matched",
		};
	}

	// If update mode is 'all' and images differ, update the baseline
	if (updateMode === "all") {
		await saveReceived(baselinePath);
		removeFailureFiles();
		return writtenBaseline("updated");
	}

	// Save received image for debugging
	await saveReceived(receivedPath);

	// core-native already wrote its diff to diffPath.
	if (result.diffOutput) {
		const dims = isImageData(normalizedReceived)
			? normalizedReceived
			: await normalize(normalizedReceived);
		await savePNG(diffPath, result.diffOutput, dims.width, dims.height);
	}

	return {
		pass: false,
		message: report(false, false, result),
		diffCount: result.diffCount,
		diffPercentage: result.diffPercentage,
		score: result.score,
		baselinePath,
		receivedPath,
		diffPath,
		snapshotStatus: "failed",
	};
}

/**
 * Compare two images directly without snapshot management
 */
export async function compareImages(
	received: ImageInput,
	baseline: ImageInput,
	options: MatcherOptions,
): Promise<ComparisonResult> {
	const result = await runComparison(
		received,
		baseline,
		options.method,
		options,
	);

	const pass = checkThreshold(options.method, result, options);

	return {
		pass,
		message: pass
			? "Images match."
			: `Images differ: ${result.diffCount ?? result.score} ${
					result.diffCount !== undefined ? "pixels" : "score"
				}`,
		diffCount: result.diffCount,
		diffPercentage: result.diffPercentage,
		score: result.score,
	};
}
