'use strict';

/*
 * Android launch planning tests (node --test tests/android-launch.test.cjs).
 * The launch descriptors below are the shapes a Google TV Launcher really serves
 * from /v1/watching; no device is needed to check what we send to `am start`.
 */

const test = require('node:test');
const assert = require('node:assert/strict');

const {
  buildForceStopCommand,
  buildLaunchShellCommand,
  executeAndroidLaunch,
  interpretLaunchResult,
  launchFailureMessage,
  normalizeAndroidLaunch,
  shellQuote,
} = require('../android-launch.js');

const NETFLIX = {
  kind: 'intent',
  uri: 'https://www.netflix.com/deeplink?payload=expireAt%3D1798841584%26movieId%253D81661161#Intent;launchFlags=0x20;component=com.netflix.ninja/.MainActivity;end',
  package: 'com.netflix.ninja',
};
const HAYSTACK = {
  kind: 'intent',
  uri: 'intent://com.haystack.android/playVideo?streamUrl=http://haystack.tv/id/T7SHzmn5b&cardPosition=2',
  package: 'com.haystack.android',
};
const PEACOCK = {
  kind: 'deeplink',
  uri: 'https://www.peacocktv.com/deeplink?deeplinkData=%7B%22type%22%3A%22PROGRAMME%22%7D',
  package: 'com.peacocktv.peacockandroid',
};
const BROWSEHERE = {
  kind: 'deeplink',
  uri: 'browsehere://com.tcl.browser/home?sourceTag=launcher_recommend&trackingClickUrl=[https://hwlauncher.example/track?event=LAUNCH]',
  package: 'com.tcl.browser',
};

test('shellQuote wraps values so the device shell sees them literally', () => {
  assert.equal(shellQuote('am start'), "'am start'");
  assert.equal(shellQuote("it's"), "'it'\\''s'");
});

test('https deep link with an #Intent wrapper keeps the URL and targets the component', () => {
  const plan = normalizeAndroidLaunch(NETFLIX);
  assert.equal(plan.uri, 'https://www.netflix.com/deeplink?payload=expireAt%3D1798841584%26movieId%253D81661161');
  assert.equal(plan.component, 'com.netflix.ninja/.MainActivity');
  assert.equal(plan.pkg, 'com.netflix.ninja');
  assert.equal(
    buildLaunchShellCommand(plan),
    "'am' 'start' '-n' 'com.netflix.ninja/.MainActivity' '-a' 'android.intent.action.VIEW' '-d' 'https://www.netflix.com/deeplink?payload=expireAt%3D1798841584%26movieId%253D81661161'",
  );
});

test('bare intent:// links pass through instead of being rejected', () => {
  const plan = normalizeAndroidLaunch(HAYSTACK);
  assert.equal(plan.uri, HAYSTACK.uri);
  assert.equal(plan.pkg, 'com.haystack.android');
  assert.match(buildLaunchShellCommand(plan), /'-d' 'intent:\/\/com\.haystack\.android\/playVideo\?streamUrl=http:\/\/haystack\.tv\/id\/T7SHzmn5b&cardPosition=2'/);
  assert.match(buildLaunchShellCommand(plan), /'-p' 'com\.haystack\.android'$/);
});

test('intent:// with a scheme fragment resolves to the underlying URI and package', () => {
  const plan = normalizeAndroidLaunch({
    kind: 'intent',
    uri: 'intent://www.example.com/watch/42#Intent;scheme=https;package=com.example.tv;end',
  });
  assert.deepEqual(plan, { uri: 'https://www.example.com/watch/42', pkg: 'com.example.tv', component: '' });
});

test('intent:// falls back to S.browser_fallback_url when no scheme is given', () => {
  const plan = normalizeAndroidLaunch({
    kind: 'intent',
    uri: 'intent:#Intent;S.browser_fallback_url=https%3A%2F%2Fexample.com%2Fmovie%2F7;end',
  });
  assert.equal(plan.uri, 'https://example.com/movie/7');
});

test('component-only intents launch by component without a data URI', () => {
  const plan = normalizeAndroidLaunch({ kind: 'intent', uri: 'intent:#Intent;component=com.example.tv/.MainActivity;end' });
  assert.equal(plan.uri, '');
  assert.equal(plan.component, 'com.example.tv/.MainActivity');
  assert.equal(buildLaunchShellCommand(plan), "'am' 'start' '-n' 'com.example.tv/.MainActivity'");
});

test('plain deep links use -a VIEW -d <uri> -p <package>', () => {
  for (const launch of [PEACOCK, BROWSEHERE]) {
    const plan = normalizeAndroidLaunch(launch);
    assert.equal(plan.uri, launch.uri);
    assert.equal(buildLaunchShellCommand(plan), `'am' 'start' '-a' 'android.intent.action.VIEW' '-d' ${shellQuote(launch.uri)} '-p' ${shellQuote(launch.package)}`);
  }
});

test('package-only launches use monkey and stay inside the launcher category', () => {
  const plan = normalizeAndroidLaunch({ kind: 'app', uri: '', package: 'com.example.tv' });
  assert.equal(buildLaunchShellCommand(plan), "'monkey' '-p' 'com.example.tv' '-c' 'android.intent.category.LAUNCHER' '1'");
});

test('force-stop is skipped for framework packages and null without a package', () => {
  assert.equal(buildForceStopCommand('com.netflix.ninja'), "'am' 'force-stop' 'com.netflix.ninja'");
  assert.equal(buildForceStopCommand('com.android.systemui'), null);
  assert.equal(buildForceStopCommand(''), null);
});

test('invalid descriptors are rejected before touching the device', () => {
  assert.throws(() => normalizeAndroidLaunch(null), /Missing launch descriptor/);
  assert.throws(() => normalizeAndroidLaunch({ package: 'com.bad;rm -rf /' }), /Invalid Android package/);
  assert.throws(() => normalizeAndroidLaunch({ uri: 'intent://x', component: 'com.x/Evil;id' }), /Invalid Android component/);
  assert.throws(() => normalizeAndroidLaunch({ uri: 'not a uri' }), /Unsupported launch URI/);
  assert.throws(() => normalizeAndroidLaunch({ uri: `https://example.com/${'a'.repeat(9000)}` }), /Launch URI too long/);
  assert.throws(() => normalizeAndroidLaunch({ kind: 'app', package: '' }), /no URI or package/);
});

test('am start reports failure on stderr while exiting 0', () => {
  const outcome = interpretLaunchResult({
    exitCode: 0,
    stdout: 'Starting: Intent { act=android.intent.action.VIEW dat=https://example.com/... pkg=com.netflix.ninja }',
    stderr: 'Error: Activity not started, unable to resolve Intent { act=android.intent.action.VIEW dat=https://example.com/... pkg=com.netflix.ninja }',
  });
  assert.equal(outcome.ok, false);
  assert.equal(outcome.reason, 'unresolved');
  assert.match(outcome.detail, /Activity not started/);
});

test('monkey reports a missing launcher activity with a non-zero exit', () => {
  const outcome = interpretLaunchResult({
    exitCode: 252,
    stdout: 'bash arg: -p\r\n** No activities found to run, monkey aborted.',
    stderr: 'data="com.example.doesnotexist"',
  });
  assert.deepEqual(outcome, { ok: false, reason: 'no-activities', detail: 'No launcher activity' });
});

test('a clean start, and an unrelated non-zero exit', () => {
  assert.deepEqual(interpretLaunchResult({ exitCode: 0, stdout: 'Starting: Intent { ... }', stderr: '' }), { ok: true, reason: 'ok', detail: '' });
  const failed = interpretLaunchResult({ exitCode: 1, stdout: '', stderr: 'error: unknown am option' });
  assert.equal(failed.ok, false);
  assert.equal(failed.reason, 'failed');
  assert.equal(failed.detail, 'error: unknown am option');
});

test('failure wording names the app instead of dumping adb output', () => {
  assert.equal(launchFailureMessage('not-installed', { provider: 'Netflix' }), 'NETFLIX IS NOT INSTALLED ON THIS ANDROID TV');
  assert.equal(launchFailureMessage('unresolved', { provider: 'Haystack News' }), 'HAYSTACK NEWS CAN\'T OPEN THIS ITEM');
  assert.equal(launchFailureMessage('no-activities', { pkg: 'com.example.tv' }), 'COM.EXAMPLE.TV CAN\'T BE STARTED FROM HERE');
  assert.equal(launchFailureMessage('failed', { provider: 'YouTube' }), 'ANDROID LAUNCH FAILED · YOUTUBE');
  assert.equal(launchFailureMessage('failed', {}), 'ANDROID LAUNCH FAILED · THIS APP');
});

const AM_UNRESOLVED = {
  exitCode: 0,
  stdout: 'Starting: Intent { act=android.intent.action.VIEW }',
  stderr: 'Error: Activity not started, unable to resolve Intent { act=android.intent.action.VIEW }',
};

function fakeShell(handler) {
  const calls = [];
  const runShell = async (command) => {
    calls.push(command);
    return handler(command, calls.length - 1);
  };
  return { calls, runShell };
}

test('a successful launch force-stops the app and then starts it', async () => {
  const { calls, runShell } = fakeShell(() => ({ exitCode: 0, stdout: 'Starting: Intent { ... }', stderr: '' }));
  const installed = [];
  const outcome = await executeAndroidLaunch(normalizeAndroidLaunch(PEACOCK), {
    runShell,
    isInstalled: async (pkg) => { installed.push(pkg); return true; },
  });
  assert.equal(outcome.ok, true);
  assert.deepEqual(calls.map((command) => command.split(' ')[1]), ["'force-stop'", "'start'"]);
  assert.deepEqual(installed, [], 'a working launch never asks about installed packages');
});

test('a silent am failure on a device without the app reports not-installed', async () => {
  const { runShell } = fakeShell((command) => (command.includes("'start'") ? AM_UNRESOLVED : { exitCode: 0, stdout: '', stderr: '' }));
  const outcome = await executeAndroidLaunch(normalizeAndroidLaunch(NETFLIX), {
    runShell,
    isInstalled: async () => false,
  });
  assert.equal(outcome.ok, false);
  assert.equal(outcome.reason, 'not-installed');
  assert.match(outcome.detail, /Activity not started/);
});

test('a silent am failure on a device with the app reports an unopenable item', async () => {
  const { runShell } = fakeShell(() => AM_UNRESOLVED);
  const outcome = await executeAndroidLaunch(normalizeAndroidLaunch(HAYSTACK), {
    runShell,
    isInstalled: async (pkg) => pkg === 'com.haystack.android',
  });
  assert.equal(outcome.reason, 'unresolved');
});

test('monkey without a launcher activity is reported as not-installed too', async () => {
  const { runShell } = fakeShell(() => ({ exitCode: 252, stdout: '** No activities found to run, monkey aborted.', stderr: '' }));
  const outcome = await executeAndroidLaunch(normalizeAndroidLaunch({ kind: 'app', uri: '', package: 'com.example.tv' }), {
    runShell,
    isInstalled: async () => false,
  });
  assert.equal(outcome.reason, 'not-installed');
});

test('an unreachable device is not blamed on the app', async () => {
  const { calls, runShell } = fakeShell(() => ({ exitCode: 1, stdout: '', stderr: "adb.exe: device 'emulator-5554' not found" }));
  let asked = false;
  const outcome = await executeAndroidLaunch(normalizeAndroidLaunch(PEACOCK), {
    runShell,
    isInstalled: async () => { asked = true; return false; },
  });
  assert.equal(outcome.reason, 'device-offline');
  assert.equal(launchFailureMessage(outcome.reason, { provider: 'Peacock' }), 'ANDROID TV IS NOT REACHABLE');
  assert.equal(asked, false);
  assert.equal(calls.length, 2);
});
