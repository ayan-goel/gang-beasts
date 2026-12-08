import { defineConfig } from '@playwright/test';

const tls = Boolean(process.env.BRAWLER_TLS_CERT && process.env.BRAWLER_TLS_KEY);
const port = Number(process.env.BRAWLER_TEST_PORT ?? 5180);
if (!Number.isInteger(port) || port < 1024 || port > 65534) throw new Error('Invalid browser test port');
const site = (tls ? 'https' : 'http') + '://127.0.0.1:' + port;
const server = 'http://127.0.0.1:' + (port + 1);
const releaseMeasurement = [
  'BRAWLER_CHECK_REGIONAL_JUMP', 'BRAWLER_CHECK_REGIONAL_PUNCH', 'BRAWLER_CHECK_REGIONAL_HEADBUTT',
].some(flag => process.env[flag] === '1');
const webCommand = releaseMeasurement ? 'npm run build && npm run preview'
  : process.env.BRAWLER_TEST_BUILT_WEB === '1' ? 'npm run preview' : 'npm run dev';

export default defineConfig({
  testDir: './tests',
  // The eight-player scenario shares one renderer host with the real-time local physics tests.
  workers: 1,
  timeout: 120_000,
  use: {
    baseURL: site, ignoreHTTPSErrors: tls, viewport: { width: 1440, height: 900 },
    // Respect an explicitly selected Linux Vulkan driver for real-time multi-client timing.
    // The software fallback test still forces SwiftShader to cover that path.
    launchOptions: process.platform === 'linux' && (process.env.VK_DRIVER_FILES || process.env.VK_ICD_FILENAMES)
      ? {args:['--use-gl=angle','--use-angle=vulkan','--enable-features=Vulkan','--disable-vulkan-surface','--ignore-gpu-blocklist']}
      : undefined,
  },
  webServer: [
    {
      command: 'cargo run --quiet --release --locked -p brawler-server --features browser-fixtures',
      url: server + '/healthz',
      env: { BRAWLER_TEST_TOUR_SEED: '4', BRAWLER_LISTEN: '127.0.0.1:' + (port + 1), BRAWLER_ORIGIN: site },
      timeout: 120_000,
    },
    {
      command: webCommand + ' -- --port ' + port + ' --strictPort',
      url: site,
      ignoreHTTPSErrors: tls,
      env: { BRAWLER_API_TARGET: server },
    },
  ],
});
