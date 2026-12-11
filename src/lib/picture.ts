/** Turns picture files into what the keyboard's screen shows. */
export const W = 320
export const H = 172
export const MAX_FRAMES = 9

/** `x` and `y` shift the crop from the center, in screen pixels. */
export type Framing = { zoom: number; x: number; y: number }

/** Reads a file's frames, thinning animations evenly to what the screen can hold. */
export async function decode(file: File): Promise<ImageBitmap[]> {
  if (!(await ImageDecoder.isTypeSupported(file.type))) return [await createImageBitmap(file)]
  const decoder = new ImageDecoder({ data: await file.arrayBuffer(), type: file.type })
  await decoder.tracks.ready
  await decoder.completed
  const count = decoder.tracks.selectedTrack?.frameCount ?? 1
  const take = Math.min(count, MAX_FRAMES)
  const out: ImageBitmap[] = []
  for (let i = 0; i < take; i++) {
    const { image } = await decoder.decode({ frameIndex: Math.floor((i * count) / take) })
    out.push(await createImageBitmap(image))
    image.close()
  }
  decoder.close()
  return out
}

/** How far the picture can shift before an edge shows. */
export function reach(img: ImageBitmap, zoom: number) {
  const s = Math.max(W / img.width, H / img.height) * zoom
  return { x: Math.max(0, (img.width * s - W) / 2), y: Math.max(0, (img.height * s - H) / 2) }
}

export function draw(g: CanvasRenderingContext2D, img: ImageBitmap, f: Framing) {
  const s = Math.max(W / img.width, H / img.height) * f.zoom
  const [w, h] = [img.width * s, img.height * s]
  g.fillStyle = '#000'
  g.fillRect(0, 0, W, H)
  g.imageSmoothingQuality = 'high'
  g.drawImage(img, (W - w) / 2 + f.x, (H - h) / 2 + f.y, w, h)
}

/** RGB565, big-endian, all frames in a row. */
export function pixels(frames: ImageBitmap[], f: Framing): Uint8Array {
  const g = new OffscreenCanvas(W, H).getContext('2d', { willReadFrequently: true }) as unknown as CanvasRenderingContext2D
  const out = new Uint8Array(frames.length * W * H * 2)
  let at = 0
  for (const img of frames) {
    draw(g, img, f)
    const { data } = g.getImageData(0, 0, W, H)
    for (let i = 0; i < data.length; i += 4) {
      const v = ((data[i]! >> 3) << 11) | ((data[i + 1]! >> 2) << 5) | (data[i + 2]! >> 3)
      out[at++] = v >> 8
      out[at++] = v & 255
    }
  }
  return out
}
