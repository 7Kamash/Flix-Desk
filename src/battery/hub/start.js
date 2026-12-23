// Runs Battery Hub's device files (drivers/, catalog.js, session.js, scale.js,
// cable.js, identity.js: unchanged, MIT, see LICENSE) without Node: this gives them the
// parts of it that they use. `host` is hub.rs.
'use strict';
(() => {
  const bytes = a => Array.from(a, b => b & 255);
  const hex = a => a.map(b => b.toString(16).padStart(2, '0')).join('');
  const unhex = s => (String(s).match(/[0-9a-f]{2}/gi) ?? []).map(b => parseInt(b, 16));
  const hex4 = n => (n || 0).toString(16).padStart(4, '0');

  // ---- what Node has
  globalThis.Buffer = { from: (v, how) => how === 'hex' ? unhex(v) : Array.from(v) };
  globalThis.process = { platform: 'win32', env: {} };
  globalThis.console = { log() {}, warn() {}, error() {} };
  const timers = new Map();
  let last = 0;
  globalThis.setTimeout = (f, ms, ...a) => { timers.set(++last, [Date.now() + (ms > 0 ? ms : 0), () => f(...a)]); return last; };
  globalThis.clearTimeout = id => void timers.delete(id);
  /// Runs what is due; says how long the next one waits, or -1 without one.
  globalThis.tick = () => {
    for (const [id, [at, f]] of [...timers]) if (at <= Date.now() && timers.delete(id)) f();
    return timers.size ? Math.max(0, Math.min(...[...timers.values()].map(t => t[0])) - Date.now()) : -1;
  };

  // ---- node-hid
  const failed = [];
  class HIDAsync {
    fail(text) {
      failed.push(this.id);
      return new Error(text);
    }
    static async open(path) {
      const device = new HIDAsync();
      device.id = host.open(path);
      if (device.id < 0) throw new Error('cannot open device with path ' + path);
      return device;
    }
    async read(ms) {
      const frame = host.read(this.id, ms > 0 ? ms : 0, false);
      if (!frame) throw this.fail('could not read from HID device');
      return frame;
    }
    async write(report) {
      if (!host.write(this.id, bytes(report))) throw this.fail('Cannot write to hid device');
      return report.length;
    }
    async getFeatureReport(number, length) {
      const report = host.getFeature(this.id, number, length);
      if (!report) throw this.fail('could not get feature report from device');
      return report;
    }
    async sendFeatureReport(report) {
      if (!host.setFeature(this.id, bytes(report))) throw this.fail('could not send feature report to device');
      return report.length;
    }
    async close() { host.close(this.id); }
  }

  // ---- the PowerShell scripts that Battery Hub starts for what node-hid can't do
  const ok = lines => ({ text: lines.map(l => l + '\n').join('') }), no = code => ({ code });
  const opened = (path, f) => {
    const id = host.open(path);
    if (id < 0) return no(2);
    try { return f(id); } finally { host.close(id); }
  };
  const scripts = {
    'get-input-report': ([path, number, size]) => opened(path, id => {
      const report = host.getInput(id, +number, +size);
      return report ? ok([hex(report)]) : no(3);
    }),
    'input-report': ([path, request, size, number, wait = 2500]) => opened(path, id => {
      const report = unhex(request).slice(0, +size);
      while (report.length < +size) report.push(0);
      if (!host.write(id, report)) return no(3);
      const lines = [];
      for (const end = Date.now() + +wait; Date.now() < end;) {
        host.sleep(50);
        const got = host.getInput(id, +number, +size);
        if (got?.[1] > 0) lines.push(hex(got));
      }
      return ok(lines);
    }),
    'output-report': ([path, reports]) => opened(path, id => {
      let sent = 0;
      for (const report of reports.split(',')) {
        sent += host.setOutput(id, unhex(report));
        host.sleep(60);
      }
      return sent ? ok(['sent ' + sent]) : no(3);
    }),
    'listen-input': ([path, wait = 5500]) => {
      const id = host.listen(path), lines = [];
      if (id < 0) return no(2);
      for (const end = Date.now() + +wait; Date.now() < end;) {
        const frame = host.read(id, Math.max(1, end - Date.now()), true);
        if (!frame) break;
        if (frame.length) lines.push(hex(frame));
      }
      host.close(id);
      return ok(lines);
    },
    'serial-exchange': args => {
      const o = { Baud: 9600, TimeoutMs: 800, FrameLength: 64, ReplyPrefix: '', ReplyLength: 64 };
      for (let i = 0; i < args.length; i++) {
        const name = args[i].slice(1);
        if (name === 'Dtr') o.Dtr = true; else o[name] = args[++i];
      }
      const frames = o.Requests.split(',').map(r => { const f = unhex(r).slice(0, +o.FrameLength); while (f.length < +o.FrameLength) f.push(0); return f; });
      const answers = host.serial(`VID_${o.Vid}&PID_${o.ProductId}`, frames, [+o.Baud, +o.TimeoutMs, !!o.Dtr], unhex(o.ReplyPrefix), +o.ReplyLength);
      return typeof answers === 'number' ? no(answers) : ok(answers.map(hex));
    },
  };
  function execFile(file, args, options, done) {
    let result = no(1);
    if (file === 'reg') result = ok(host.containers().flatMap(([device, id]) => [`HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Enum\\${device}`, `    ContainerID    REG_SZ    ${id}`]));
    else if (file === 'tasklist.exe') result = ok(host.processes().map(name => `"${name}","0"`));
    else {
      const at = args.indexOf('-File'), script = scripts[/([^\\/]+)\.ps1$/.exec(args[at + 1])?.[1]];
      if (script) result = script(args.slice(at + 2));
    }
    Promise.resolve().then(() => done(result.code ? Object.assign(new Error('exit code ' + result.code), { code: result.code }) : null, result.text ?? '', ''));
  }

  // ---- the files
  const built = {
    'node-hid': { HIDAsync, devicesAsync: async () => host.list() },
    child_process: { execFile },
    path: { join: (...parts) => parts.join('/') },
  };
  const modules = {};
  const requireFrom = folder => name => {
    if (built[name]) return built[name];
    const path = folder.slice();
    for (const part of name.split('/')) if (part === '..') path.pop(); else if (part !== '.') path.push(part);
    let file = path.join('/');
    if (!host.file(file + '.js')) file += '/index';
    if (modules[file]) return modules[file].exports;
    const source = host.file(file + '.js'), module = modules[file] = { exports: {} };
    if (!source) throw new Error('no file ' + file);
    new Function('module', 'exports', 'require', '__dirname', source)(module, module.exports, requireFrom(file.split('/').slice(0, -1)), '.');
    return module.exports;
  };
  const require = requireFrom([]);
  const { listLogicalDevices } = require('./catalog'), { detectDriver } = require('./drivers'), { expandReceivers } = require('./drivers/lightspeed');
  const { familyOf } = require('./cable'), table = require('./drivers/table'), session = require('./session');

  // ---- what kind of thing it is: icons.js of Battery Hub, then what Windows says it does
  function kindOf(device, driver) {
    const entry = driver.id === 'tabled' ? table.find(device) : null;
    if (table.iconKind(device) && entry) return entry.kind;
    if (['mouse', 'keyboard', 'headset', 'controller'].includes(device.deviceType)) return device.deviceType;
    const name = `${device.product} ${entry?.name ?? ''}`.toLowerCase();
    if (['mchose', 'audeze', 'inzone', 'inzone-serial', 'atk-serial', 'kraken-serial', 'barracuda-x', 'logitech-f2', 'pulse3d', 'turtle-beach'].includes(driver.id)
      || /headset|headphone|earbud|buds|\b(barracuda|blackshark|kraken|nari|arctis|cloud|void|virtuoso|hs80)\b/.test(name)) return 'headset';
    if (['playstation', 'nintendo', 'controllers'].includes(driver.id) || /xbox|controller|gamepad|dualsense|joy-?con/.test(name)) return 'controller';
    if (['kysona', 'hs6209', 'cosmic-byte', 'beken', 'zowie', 'darmoshark', 'elecom', 'bitmouse', 'mchose-mouse', 'rawm', 'bloody', 'msi-gm41'].includes(driver.id) || /mouse|\bmx (master|anywhere)\b/.test(name)) return 'mouse';
    if (['corsair-nxp', 'cherry'].includes(driver.id) || /keyboard|blackwidow|huntsman|deathstalker|\bkeys\b/.test(name)) return 'keyboard';
    const does = usage => device.channels.some(c => c.usagePage === 1 && c.usage === usage);
    return does(4) || does(5) ? 'controller' : does(2) ? 'mouse' : does(6) ? 'keyboard' : driver.id === 'razer' ? 'mouse' : 'other';
  }

  /// The MCHOSE V9 Turbo+: Battery Hub reads it with a Python program that
  /// sends this (headset_reader.py).
  async function askMchose(driver, device) {
    const channel = device.channels.find(c => c.usagePage === 0xff90);
    if (!channel) throw new Error('no command channel');
    return require('./drivers/exchange').exchange(channel, [0x55, 0x65, 0x01, ...new Array(61).fill(0)], driver.parseFrame);
  }

  let live = [];
  /// The devices that can be read.
  globalThis.look = async () => {
    const all = await expandReceivers(await listLogicalDevices());
    live = all.filter(d => !d.expanded).map(device => ({ device, driver: detectDriver(device) })).filter(x => x.driver);
    return live.map(({ device, driver }) => {
      const entry = driver.id === 'tabled' ? table.find(device) : null, family = familyOf(device, driver.id);
      return { id: String(device.id), usb: `${hex4(device.vendorId)}:${hex4(device.productId)}`, kind: kindOf(device, driver), driver: driver.id,
        // A receiver is often just called that; then the list knows better.
        name: !entry || !/receiver|dongle|unknown|^usb|^wireless|^2\.4/i.test(device.product) ? device.product.replace('Unknown device', '') : entry.name.replace(/ \((cable|HP|dongle)\)$/, ''),
        family: family?.key ?? null, cable: family?.cable === true || !!entry?.wired };
    });
  };
  globalThis.ask = async n => {
    const { device, driver } = live[n];
    const reading = await (driver.readBattery ? driver.readBattery(device) : askMchose(driver, device));
    return { percent: Math.round(Math.min(100, Math.max(0, reading.capacity))), charging: typeof reading.charging === 'boolean' ? reading.charging : null };
  };
  /// Runs one of them; `out` has the answer when it is there.
  globalThis.begin = (name, ...args) => {
    globalThis.out = undefined;
    // session.js opens these anew and leaves the old ones, for a reason that isn't there here.
    for (const old of failed.splice(0)) host.close(old);
    globalThis[name](...args).then(value => { out = JSON.stringify({ value }); }, e => { out = JSON.stringify({ error: String(e?.message ?? e) }); });
  };
})();
