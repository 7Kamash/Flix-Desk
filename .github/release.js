// Everything about a release that isn't building it:
//   node .github/release.js version 1.2.0          writes the number in every file
//   node .github/release.js check v1.2.0           is it the same everywhere, with its news?
//   node .github/release.js files v1.2.0 <folder>  latest.json, SHA256SUMS.txt and notes.md for the setup in there
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const root = path.join(__dirname, '..'), at = f => path.join(root, f), read = f => fs.readFileSync(at(f), 'utf8');
const [what, tag = '', folder] = process.argv.slice(2), version = tag.replace(/^v/, '');
const stop = text => { console.error(text); process.exit(1); };
if (!/^\d+\.\d+\.\d+$/.test(version)) stop('which version? such as 1.2.0');
// Where the number stands: the first match in each file.
const places = [
  ['Cargo.toml', /^version = "([\d.]+)"/m], ['installer/Cargo.toml', /^version = "([\d.]+)"/m],
  ['tauri.conf.json', /"version": "([\d.]+)"/], ['installer/tauri.conf.json', /"version": "([\d.]+)"/],
  ['Cargo.lock', /name = "flix-desk"\r?\nversion = "([\d.]+)"/], ['installer/Cargo.lock', /name = "flix-desk-setup"\r?\nversion = "([\d.]+)"/],
];
// Copies up to 1.3 ask for the setup by its old name, so it is there twice.
const setup = 'Flix-Desk-Setup.exe', older = 'GlassBar-Setup.exe', news = JSON.parse(read('ui/news.json'))[version];

if (what === 'version') {
  for (const [file, where] of places) fs.writeFileSync(at(file), read(file).replace(where, (line, old) => line.replace(`"${old}"`, `"${version}"`)));
  console.log(`${version} everywhere.` + (news ? '' : ' Now its news: ui/news.json.'));
} else if (what === 'check') {
  const wrong = places.map(([file, where]) => [file, read(file).match(where)?.[1]]).filter(([, found]) => found !== version);
  if (wrong.length) stop(`not ${version}:\n` + wrong.map(w => w.join(': ')).join('\n'));
  if (!news?.en?.length || !news.ar?.length) stop(`ui/news.json says nothing about ${version}`);
  console.log(`${version}: fine`);
} else if (what === 'files') {
  const file = fs.readFileSync(path.join(folder, setup)), sha256 = crypto.createHash('sha256').update(file).digest('hex');
  const put = (name, text) => fs.writeFileSync(path.join(folder, name), text);
  // What an installed Flix Desk reads (src/update.rs).
  put('latest.json', JSON.stringify({ version, size: file.length, sha256 }) + '\n');
  fs.copyFileSync(path.join(folder, setup), path.join(folder, older));
  put('SHA256SUMS.txt', `${sha256}  ${setup}\n${sha256}  ${older}\n`);
  const list = entries => entries.map(([, title, text]) => `- **${title}**: ${text}`).join('\n');
  put('notes.md', `${list(news.en)}

<div dir="rtl">

${list(news.ar)}

</div>

---

**${setup}** is all you need. Inside Flix Desk the update shows up by itself, and your settings stay as they are.
Flix Desk was called GlassBar until 1.3. ${older} is the same file under its old name, for copies of that time that update themselves.

SHA-256: \`${sha256}\`
Built on GitHub from this tag. To check: \`gh attestation verify ${setup} -R ${process.env.GITHUB_REPOSITORY || 'Sattout-Flix/Flix-Desk'}\`
`);
  console.log(`${setup}: ${file.length} bytes, ${sha256}`);
} else stop('version, check or files');
