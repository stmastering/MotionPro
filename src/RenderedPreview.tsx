import { useEffect, useRef } from "react";

export type DevelopAdjustments = {
  exposure: number;
  contrast: number;
  highlights: number;
  shadows: number;
  whites: number;
  blacks: number;
  temperature: number;
  tint: number;
};

type Props = { src: string; alt: string; adjustments: DevelopAdjustments };

const clamp = (value: number) => Math.max(0, Math.min(255, value));

export default function RenderedPreview({ src, alt, adjustments }: Props) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const image = new Image();
    image.onload = () => {
      const scale = Math.min(1, 2000 / Math.max(image.naturalWidth, image.naturalHeight));
      const width = Math.max(1, Math.round(image.naturalWidth * scale));
      const height = Math.max(1, Math.round(image.naturalHeight * scale));
      canvas.width = width;
      canvas.height = height;
      const context = canvas.getContext("2d", { willReadFrequently: true });
      if (!context) return;
      context.drawImage(image, 0, 0, width, height);
      const frame = context.getImageData(0, 0, width, height);
      const pixels = frame.data;
      const exposure = 2 ** adjustments.exposure;
      const contrast = (259 * (adjustments.contrast + 255)) / (255 * (259 - adjustments.contrast));
      const temperature = adjustments.temperature * 0.55;
      const tint = adjustments.tint * 0.35;
      const highlights = adjustments.highlights / 100;
      const shadows = adjustments.shadows / 100;
      const whites = adjustments.whites * 0.42;
      const blacks = adjustments.blacks * 0.42;

      for (let i = 0; i < pixels.length; i += 4) {
        const originalR = pixels[i];
        const originalG = pixels[i + 1];
        const originalB = pixels[i + 2];
        const luminance = (0.2126 * originalR + 0.7152 * originalG + 0.0722 * originalB) / 255;
        const shadowWeight = (1 - luminance) ** 2;
        const highlightWeight = luminance ** 2;
        const tonal = (shadows * shadowWeight * 90) + (highlights * highlightWeight * 90)
          + (whites * highlightWeight) + (blacks * shadowWeight);
        pixels[i] = clamp((originalR * exposure - 128) * contrast + 128 + tonal + temperature - tint);
        pixels[i + 1] = clamp((originalG * exposure - 128) * contrast + 128 + tonal + tint);
        pixels[i + 2] = clamp((originalB * exposure - 128) * contrast + 128 + tonal - temperature - tint);
      }
      context.putImageData(frame, 0, 0);
    };
    image.onerror = () => {
      const context = canvas.getContext("2d");
      if (context) context.clearRect(0, 0, canvas.width, canvas.height);
    };
    image.src = src;
    return () => { image.onload = null; image.onerror = null; };
  }, [src, adjustments]);

  return <canvas ref={canvasRef} role="img" aria-label={alt} className="rendered-preview" />;
}
