import { rm } from "node:fs/promises";
import path from "node:path";
import { paths } from "./paths";

/** Where the files of one entry live under `.blazediff/`. */
export function entryFiles(id: string, cwd?: string) {
	const p = paths(cwd);
	const judgmentDir = path.join(p.judgments, id);
	return {
		baseline: path.join(p.baselines, `${id}.png`),
		actual: path.join(p.actual, `${id}.png`),
		diff: path.join(p.actual, `${id}.diff.png`),
		judgmentDir,
		request: path.join(judgmentDir, "request.json"),
		verdict: path.join(judgmentDir, "verdict.json"),
	};
}

/** Remove what a check left for one entry. The baseline stays. */
export async function removeCheckFiles(
	id: string,
	cwd?: string,
): Promise<void> {
	const files = entryFiles(id, cwd);
	await Promise.all([
		rm(files.actual, { force: true }),
		rm(files.diff, { force: true }),
		rm(files.judgmentDir, { recursive: true, force: true }),
	]);
}
