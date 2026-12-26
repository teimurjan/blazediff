export const getCodec = async (codec?: string) => {
	if (!codec || codec === "pngjs") {
		const { default: c } = await import("@blazediff/codec-pngjs");
		return c;
	}
	if (codec === "sharp") {
		const { default: c } = await import("@blazediff/codec-sharp");
		return c;
	}
	if (codec === "jsquash-png") {
		const { default: c } = await import("@blazediff/codec-jsquash-png");
		return c;
	}
	throw new Error(`Unknown codec: ${codec}`);
};
