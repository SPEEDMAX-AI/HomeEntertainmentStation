/*
 * Android TV launch planning for the Relay TV control service.
 *
 * Launchers hand us three shapes of `launch` descriptor (see
 * docs/desktop/launcher-watching-api.md), and `adb shell am start` reports failure by
 * printing to stderr while still exiting 0. Keeping the translation and the
 * result interpretation here makes both unit-testable without a device.
 */

export function shellQuote(value) {
  return `'${String(value).replace(/'/g, `'\\''`)}'`;
}

function splitIntentFragment(rawUri) {
  const index = rawUri.search(/#Intent;/i);
  if (index < 0) return { base: rawUri, params: null };
  const base = rawUri.slice(0, index);
  const fragment = rawUri.slice(index + '#Intent;'.length).replace(/;end$/i, '');
  const params = {};
  for (const part of fragment.split(';')) {
    const eq = part.indexOf('=');
    if (eq > 0) params[part.slice(0, eq)] = part.slice(eq + 1);
  }
  return { base, params };
}

/**
 * Turn a Launcher `launch` descriptor into the pieces `am start` needs.
 *
 * - `intent://host/path#Intent;scheme=https;...;end` becomes the underlying
 *   https URI (what `am` cannot resolve is the `intent:` wrapper).
 * - A plain https deep link carrying Android's `#Intent;...;end` suffix keeps
 *   the URI without the wrapper and launches the named component directly.
 * - A bare `intent://...` link without a wrapper is real data that the target
 *   app registers for (Haystack News does), so it is passed through unchanged
 *   instead of being rejected.
 */
export function normalizeAndroidLaunch(launch) {
  if (!launch || typeof launch !== 'object') throw new Error('Missing launch descriptor');
  let rawUri = typeof launch.uri === 'string' ? launch.uri.trim() : '';
  let pkg = typeof launch.package === 'string' ? launch.package.trim() : '';
  let component = typeof launch.component === 'string' ? launch.component.trim() : '';
  if (rawUri.length > 8000) throw new Error('Launch URI too long');

  let uri = rawUri;
  if (rawUri) {
    const { base, params } = splitIntentFragment(rawUri);
    if (params?.package) pkg = params.package.trim();
    if (params?.component) component = params.component.trim();
    if (/^intent:/i.test(rawUri)) {
      const body = base.slice('intent:'.length);
      const scheme = params?.scheme;
      if (scheme && body && body !== '//') {
        uri = body.startsWith('/') ? `${scheme}:${body}` : `${scheme}://${body}`;
      } else if (params?.['S.browser_fallback_url']) {
        try { uri = decodeURIComponent(params['S.browser_fallback_url']); } catch { uri = rawUri; }
      } else if (component) {
        uri = body && body !== '//' ? base : '';
      } else {
        uri = rawUri;
      }
    } else if (params) {
      uri = base;
    }
  }

  if (component.startsWith('.') && pkg) component = `${pkg}${component}`;
  if (pkg && !/^[A-Za-z0-9_.]+$/.test(pkg)) throw new Error('Invalid Android package');
  if (component && !/^[A-Za-z0-9_.$/]+$/.test(component)) throw new Error('Invalid Android component');
  if (uri && !/^[a-z][a-z0-9+.-]*:/i.test(uri)) throw new Error('Unsupported launch URI');
  if (!uri && !pkg && !component) throw new Error('Launch descriptor has no URI or package');

  return { uri, pkg, component };
}

/** Repeated Deep Links otherwise just resume the existing Activity. */
export function buildForceStopCommand(pkg) {
  if (!pkg || pkg.startsWith('com.android.')) return null;
  return ['am', 'force-stop', pkg].map(shellQuote).join(' ');
}

export function buildLaunchShellCommand({ uri, pkg, component }) {
  if (uri) {
    const args = ['am', 'start'];
    if (component) args.push('-n', component);
    args.push('-a', 'android.intent.action.VIEW', '-d', uri);
    if (pkg && !component) args.push('-p', pkg);
    return args.map(shellQuote).join(' ');
  }
  if (component) return ['am', 'start', '-n', component].map(shellQuote).join(' ');
  return ['monkey', '-p', pkg, '-c', 'android.intent.category.LAUNCHER', '1'].map(shellQuote).join(' ');
}

function lastOutputLine(text) {
  const lines = String(text).split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
  return (lines[lines.length - 1] || '').slice(0, 160);
}

/**
 * `am start` exits 0 even when nothing was started; the failure only shows up on
 * stderr. `monkey` exits non-zero with its own wording.
 */
export function interpretLaunchResult({ exitCode = 0, stdout = '', stderr = '' } = {}) {
  const text = `${stderr}\n${stdout}`;
  if (/device offline|device '.*' not found|no devices\/emulators found|error: closed/i.test(stderr)) {
    return { ok: false, reason: 'device-offline', detail: lastOutputLine(stderr) };
  }
  if (/No activities found to run|monkey aborted/i.test(text)) {
    return { ok: false, reason: 'no-activities', detail: 'No launcher activity' };
  }
  if (/Activity not started|unable to resolve Intent|Error type 3|Permission Denial/i.test(text)) {
    return { ok: false, reason: 'unresolved', detail: lastOutputLine(stderr) || lastOutputLine(stdout) };
  }
  if (exitCode !== 0) {
    return { ok: false, reason: 'failed', detail: lastOutputLine(stderr) || lastOutputLine(stdout) || `adb exited with ${exitCode}` };
  }
  return { ok: true, reason: 'ok', detail: '' };
}

/** Short status-strip wording; raw adb output stays in the response detail. */
export function launchFailureMessage(reason, { provider, pkg } = {}) {
  const label = String(provider || pkg || 'this app').toUpperCase();
  if (reason === 'device-offline') return 'ANDROID TV IS NOT REACHABLE';
  if (reason === 'not-installed') return `${label} IS NOT INSTALLED ON THIS ANDROID TV`;
  if (reason === 'unresolved') return `${label} CAN'T OPEN THIS ITEM`;
  if (reason === 'no-activities') return `${label} CAN'T BE STARTED FROM HERE`;
  return `ANDROID LAUNCH FAILED · ${label}`;
}

/**
 * Run one launch on the device and decide what really happened.
 *
 * `runShell(command, timeoutMs)` -> { exitCode, stdout, stderr }.
 * `isInstalled(pkg)` -> boolean; only asked after a failed start, to tell
 * "this TV doesn't have the app" from "the app can't open this item".
 */
export async function executeAndroidLaunch(plan, { runShell, isInstalled }) {
  // Android may simply resume an already-open Activity for a repeated VIEW intent.
  // Stop the target app first so every Deep Link is a fresh launch/playback.
  const stopCommand = buildForceStopCommand(plan.pkg);
  if (stopCommand) await runShell(stopCommand, 10000);

  const outcome = interpretLaunchResult(await runShell(buildLaunchShellCommand(plan), 15000));
  if (outcome.ok) return outcome;

  let reason = outcome.reason;
  if (plan.pkg && isInstalled && (reason === 'unresolved' || reason === 'no-activities')) {
    if (!(await isInstalled(plan.pkg))) reason = 'not-installed';
  }
  return { ...outcome, reason };
}

