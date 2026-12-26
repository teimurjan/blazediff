import type { Image } from "../types";
import { getCodec } from "./_codec";

export interface ScoreCommand {
	printUsage: () => void;
	/** Printed before the score, e.g. `SSIM score`. */
	scoreLabel: string;
	/** Printed with the output path, e.g. `SSIM map`. */
	mapName: string;
	/** The command's own flags that take a value. */
	valueFlags?: Record<string, (value: string) => void>;
	/** The command's own flags that take no value. */
	switches?: Record<string, () => void>;
	/** Printed between the dimensions and the score. */
	details?: () => string[];
	compare: (
		a: Image,
		b: Image,
		output: Image | undefined,
	) => { kind: "compared"; score: number } | { kind: "dimension-mismatch" };
}

/**
 * Runs `<image1> <image2> [flags]` for a similarity metric and exits: 0 when
 * the score is at least 0.95, 1 when it is lower or on any error.
 */
export async function runScoreCommand({
	printUsage,
	scoreLabel,
	mapName,
	valueFlags = {},
	switches = {},
	details,
	compare,
}: ScoreCommand): Promise<void> {
	try {
		const args = process.argv.slice(2);

		if (args.length === 0 || args.includes("-h") || args.includes("--help")) {
			printUsage();
			process.exit(0);
		}

		if (args.length < 2) {
			console.error("Error: Two image paths are required");
			printUsage();
			process.exit(1);
		}

		const image1 = args[0];
		const image2 = args[1];
		let outputPath: string | undefined;
		let codecName: string | undefined;

		const setOutputPath = (value: string) => {
			outputPath = value;
		};
		const flags = new Map<string, (value: string) => void>([
			["-o", setOutputPath],
			["--output", setOutputPath],
			[
				"--codec",
				(value) => {
					codecName = value;
				},
			],
			...Object.entries(valueFlags),
		]);
		const toggles = new Map(Object.entries(switches));

		for (let i = 2; i < args.length; i++) {
			const arg = args[i];
			const nextArg = args[i + 1];
			const setValue = flags.get(arg);
			const toggle = toggles.get(arg);

			if (setValue) {
				// A flag without a value is ignored.
				if (nextArg) {
					setValue(nextArg);
					i++;
				}
			} else if (toggle) {
				toggle();
			} else {
				console.error(`Unknown option: ${arg}`);
				printUsage();
				process.exit(1);
			}
		}

		const codec = await getCodec(codecName);

		// Load images
		const [img1, img2] = await Promise.all([
			codec.read(image1),
			codec.read(image2),
		]);

		// Prepare output buffer if needed
		let outputData: Uint8Array | undefined;
		if (outputPath) {
			outputData = new Uint8Array(img1.data.length);
		}
		const output = outputData && {
			data: outputData,
			width: img1.width,
			height: img1.height,
		};

		const startTime = performance.now();
		const comparison = compare(img1, img2, output);
		const duration = performance.now() - startTime;
		if (comparison.kind === "dimension-mismatch") {
			throw new Error(
				`Image dimensions do not match: ${img1.width}x${img1.height} vs ${img2.width}x${img2.height}`,
			);
		}
		const { score } = comparison;

		// Write output if needed
		if (outputPath && output) {
			await codec.write(output, outputPath);
		}

		console.log(`completed in: ${duration.toFixed(2)}ms`);
		console.log(`dimensions: ${img1.width}x${img1.height}`);
		for (const line of details?.() ?? []) {
			console.log(line);
		}
		console.log(
			`${scoreLabel}: ${score.toFixed(6)} (0=different, 1=identical)`,
		);
		console.log(`similarity: ${(score * 100).toFixed(2)}%`);

		if (outputPath && output) {
			console.log(`${mapName} saved to: ${outputPath}`);
		}

		if (score < 0.95) {
			process.exit(1);
		} else {
			console.log(`Images are highly similar!`);
			process.exit(0);
		}
	} catch (error) {
		console.error(
			"Error:",
			error instanceof Error ? error.message : String(error),
		);
		process.exit(1);
	}
}
