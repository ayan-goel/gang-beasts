import type { GraphicsPreset } from './graphicsPreference';

export function softwareGraphics(driver: string) {
  return /swiftshader|llvmpipe|softpipe|software rasterizer|microsoft basic render driver/i.test(driver);
}

export function skylineQuality(driver: string, deviceRatio: number, preset: GraphicsPreset = 'auto', viewportPixels?: number) {
  const software = softwareGraphics(driver);
  // Software rasterization shares the CPU with input delivery. A high-resolution
  // shadow pass on each client can stall the next input past the server's hold deadline.
  const quality = preset === 'auto' ? (software ? 'low' : 'medium') : preset;
  if (quality === 'low') {
    const ratio = .75 * Math.min(deviceRatio, 1);
    const pixelRatio = software && viewportPixels !== undefined ? Math.min(ratio, Math.sqrt(230400 / Math.max(1,viewportPixels))) : ratio;
    return {pixelRatio, shadowSize:512, basic:true};
  }
  const high = quality === 'high';
  return {pixelRatio:Math.min(deviceRatio, high ? 2 : 1.5), shadowSize:high ? 2048 : 1024, basic:false};
}

export function graphicsDriver(gl: WebGL2RenderingContext | WebGLRenderingContext) {
  const info = gl.getExtension('WEBGL_debug_renderer_info');
  return info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : '';
}
