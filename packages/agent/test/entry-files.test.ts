import { existsSync } from "node:fs";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { entryFiles, removeCheckFiles } from "../src/entry-files";

describe("entry files", () => {
	let cwd: string;

	beforeEach(async () => {
		cwd = await mkdtemp(path.join(os.tmpdir(), "blazediff-entry-"));
	});

	afterEach(async () => {
		await rm(cwd, { recursive: true, force: true });
	});

	it("keeps the on-disk layout of one entry", () => {
		const root = path.join(cwd, ".blazediff");
		expect(entryFiles("home", cwd)).toEqual({
			baseline: path.join(root, "baselines", "home.png"),
			actual: path.join(root, "actual", "home.png"),
			diff: path.join(root, "actual", "home.diff.png"),
			judgmentDir: path.join(root, "judgments", "home"),
			request: path.join(root, "judgments", "home", "request.json"),
			verdict: path.join(root, "judgments", "home", "verdict.json"),
		});
	});

	it("removes the check files and keeps the baseline", async () => {
		const files = entryFiles("home", cwd);
		await mkdir(path.dirname(files.baseline), { recursive: true });
		await mkdir(path.dirname(files.actual), { recursive: true });
		await mkdir(files.judgmentDir, { recursive: true });
		for (const file of [files.baseline, files.actual, files.diff]) {
			await writeFile(file, "x");
		}

		await removeCheckFiles("home", cwd);

		expect(existsSync(files.baseline)).toBe(true);
		expect(existsSync(files.actual)).toBe(false);
		expect(existsSync(files.diff)).toBe(false);
		expect(existsSync(files.judgmentDir)).toBe(false);
	});
});
