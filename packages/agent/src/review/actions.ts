import { existsSync } from "node:fs";
import { copyFile, mkdir } from "node:fs/promises";
import path from "node:path";
import type { Verdict } from "../diff/verdict";
import { entryFiles, removeCheckFiles } from "../entry-files";
import { writeVerdict } from "../judge/persist";
import { readReport, writeReport } from "../report/json";
import type { CheckReport, CheckResult } from "../types";
import { mapResultToEntry } from "./map";
import type { ReviewEntry } from "./types";

function recountReport(report: CheckReport): void {
	const passed = report.results.filter((r) => r.status === "pass").length;
	const pending = report.results.filter(
		(r) => r.status === "needs-judgment",
	).length;
	report.passed = passed;
	report.pendingJudgments = pending;
	report.failed = report.results.length - passed - pending;
}

/**
 * Approve = accept the reviewed candidate: promote the existing
 * `actual/<id>.png` to the baseline (no re-screenshot) and drop the now-stale
 * actual/diff/judgment artifacts. The report entry flips to a passing,
 * approved state so it stays green in CI and lingers in the UI's "Done" tab.
 */
export async function approveEntry(
	id: string,
	cwd: string = process.cwd(),
): Promise<ReviewEntry | null> {
	const files = entryFiles(id, cwd);
	if (!existsSync(files.actual)) return null;

	await mkdir(path.dirname(files.baseline), { recursive: true });
	await copyFile(files.actual, files.baseline);
	await removeCheckFiles(id, cwd);

	const report = await readReport(cwd);
	const result = report?.results.find((r) => r.id === id);
	if (!report || !result) return null;

	result.status = "pass";
	result.review = "approved";
	result.diffPercentage = undefined;
	result.diffCount = undefined;
	result.regions = undefined;
	result.verdict = undefined;
	result.diffPath = undefined;
	recountReport(report);
	await writeReport(report, cwd);

	return mapResultToEntry(result);
}

/**
 * Reject = confirm a regression. Write a `regression-likely` verdict.json so
 * `check --apply-judgments` keeps the entry failing, and record the decision
 * in the report so the UI reflects it on reload.
 */
export async function rejectEntry(
	id: string,
	cwd: string = process.cwd(),
): Promise<ReviewEntry | null> {
	const report = await readReport(cwd);
	const result = report?.results.find((r) => r.id === id);
	if (!report || !result) return null;

	const verdict: Verdict = {
		label: "regression-likely",
		headline: result.verdict?.headline ?? "Confirmed regression during review",
		rationale: result.verdict?.rationale ?? [],
		action: "investigate",
	};

	await mkdir(entryFiles(id, cwd).judgmentDir, { recursive: true });
	await writeVerdict({ id, verdict, rationale: "rejected via review" }, cwd);

	const updated: CheckResult = {
		...result,
		status: "fail",
		review: "rejected",
		verdict,
	};
	report.results = report.results.map((r) => (r.id === id ? updated : r));
	recountReport(report);
	await writeReport(report, cwd);

	return mapResultToEntry(updated);
}
