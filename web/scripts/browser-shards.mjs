import { spawn } from 'node:child_process';
import { createWriteStream } from 'node:fs';
import { mkdir, readFile } from 'node:fs/promises';
import { availableParallelism } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const web = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const cpuCount = availableParallelism();
const count = Number(process.argv[2] ?? Math.max(1, Math.floor(cpuCount / 8)));
const firstPort = Number(process.env.BRAWLER_TEST_PORT ?? 5180);
if (!Number.isInteger(count) || count < 1 || count > cpuCount ||
    !Number.isInteger(firstPort) || firstPort < 1024 || firstPort + 2 * count - 1 > 65535) {
  throw new Error('Expected a positive shard count within the available CPUs and a valid range of port pairs.');
}

const started = Date.now();
const run = join(web, 'test-results', 'shards', String(started));
const cli = join(web, 'node_modules', '@playwright', 'test', 'cli.js');
const children = new Set();
let cpus;
if (process.platform === 'linux') {
  const status = await readFile('/proc/self/status', 'utf8');
  const allowed = status.match(/^Cpus_allowed_list:\s*(.+)$/m)[1];
  cpus = allowed.split(',').flatMap(range => {
    const [first, last = first] = range.split('-').map(Number);
    return Array.from({length:last-first+1}, (_, offset) => first+offset);
  });
}
for (const signal of ['SIGINT', 'SIGTERM']) {
  process.on(signal, () => {
    process.exitCode = 1;
    for (const child of children) child.kill('SIGINT');
  });
}

async function runShard(index) {
  const shard = index + 1;
  const folder = join(run, String(shard));
  await mkdir(folder, {recursive:true});
  const log = createWriteStream(join(folder, 'browser.log'));
  const report = join(folder, 'report.json');
  const args = [cli, 'test', '--workers=1', '--shard', shard + '/' + count,
    '--reporter=line,json', '--output', join(folder, 'artifacts')];
  // Keep a busy multi-player GPU process from delaying another shard's input or heartbeat.
  const lane = cpus?.slice(Math.floor(index*cpus.length/count), Math.floor(shard*cpus.length/count));
  const child = spawn(lane ? 'taskset' : process.execPath,
    lane ? ['--cpu-list',lane.join(','),process.execPath,...args] : args, {
    cwd:web, stdio:['ignore', 'pipe', 'pipe'],
    env:{...process.env, BRAWLER_TEST_PORT:String(firstPort + 2 * index),
      BRAWLER_VITE_CACHE_DIR:join(web, 'node_modules', '.cache', 'vite-shard-' + shard),
      PLAYWRIGHT_JSON_OUTPUT_FILE:report},
  });
  children.add(child);
  child.stdout.pipe(log, {end:false});
  child.stderr.pipe(log, {end:false});
  const code = await new Promise((complete, reject) => {
    child.once('error', reject);
    child.once('close', complete);
  }).finally(() => {children.delete(child); log.end();});
  const result = JSON.parse(await readFile(report, 'utf8'));
  const {expected, unexpected, flaky, skipped, duration} = result.stats;
  console.log('Shard %d/%d: %d passed, %d failed, %d flaky, %d skipped (%ds)',
    shard, count, expected, unexpected, flaky, skipped, Math.round(duration / 1000));
  return {ok:code === 0 && !flaky && !unexpected, expected, unexpected, flaky, skipped};
}

console.log('Running %d isolated browser shards; reports in %s', count, run);
const results = await Promise.allSettled(Array.from({length:count}, (_, i) => runShard(i)));
let tests = 0;
for (const result of results) {
  if (result.status === 'rejected') { console.error(result.reason); process.exitCode = 1; continue; }
  const {ok, expected, unexpected, flaky, skipped} = result.value;
  tests += expected + unexpected + flaky + skipped;
  if (!ok) process.exitCode = 1;
}
console.log('%d tests in %ds wall time', tests, Math.round((Date.now() - started) / 1000));
