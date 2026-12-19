/** The largest image the server would take; checked here before any work. */
const MAX_BYTES = 10 * 1024 * 1024

/** Hashes an image in the browser with the server's own code, built to WebAssembly. The module
 *  loads on first use, and the image itself is never sent anywhere. */
export async function hashImage(file: File): Promise<{ sha256: string; dhash?: string }> {
  if (file.size > MAX_BYTES) throw new Error("The file is too large. Images can be up to 10 MB.")
  const wasm = await import("@ostrakondb/hashing-wasm")
  await wasm.default()
  try {
    const hashes = wasm.hashImage(new Uint8Array(await file.arrayBuffer()))
    return { sha256: hashes.sha256, dhash: hashes.dhash ?? undefined }
  } catch (reason) {
    throw new Error(typeof reason === "string" ? reason : "The image could not be read.")
  }
}
