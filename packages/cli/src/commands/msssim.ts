#!/usr/bin/env node

import msssim from "@blazediff/ssim/msssim";
import { runScoreCommand } from "./_score-shared";

function printUsage(): void {
	console.log(`
Usage: blazediff-cli msssim <image1> <image2> [options]

Arguments:
  image1    Path to the first image
  image2    Path to the second image

Options:
  -o, --output <path>    Output path for MS-SSIM map visualization
  --codec <name>         Specify codec to use (pngjs, sharp, jsquash-png)
  -h, --help             Show this help message

Examples:
  blazediff msssim image1.png image2.png
  blazediff msssim image1.png image2.png -o msssim-map.png
`);
}

export default async function main(): Promise<void> {
	await runScoreCommand({
		printUsage,
		scoreLabel: "MS-SSIM score",
		mapName: "MS-SSIM map",
		compare: (a, b, output) => msssim(a, b, { output }),
	});
}

if (typeof require !== "undefined" && require.main === module) {
	main();
}
