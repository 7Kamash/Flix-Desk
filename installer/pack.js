// Puts Flix Desk and the installer together: node pack.js <FlixDesk.exe>
// <flix-desk-setup.exe> <licenses folder> <out.exe>
const fs = require('fs'), path = require('path'), zlib = require('zlib');
const [, , program, setup, licenses, out] = process.argv;
const table = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0; });
const crc = b => { let c = ~0; for (const x of b) c = table[(c ^ x) & 255] ^ (c >>> 8); return ~c >>> 0; };
const files = [['FlixDesk.exe', program], ...fs.readdirSync(licenses).sort().map(f => ['licenses/' + f, path.join(licenses, f)])];
const parts = [], list = [];
let at = 0;
for (const [name, file] of files) {
  const raw = fs.readFileSync(file), packed = zlib.deflateRawSync(raw, { level: 9 }), n = Buffer.from(name), head = Buffer.alloc(26);
  head.writeUInt16LE(20, 0); head.writeUInt16LE(0x800, 2); head.writeUInt16LE(8, 4); head.writeUInt16LE(0, 6); head.writeUInt16LE(0x5b96, 8);
  head.writeUInt32LE(crc(raw), 10); head.writeUInt32LE(packed.length, 14); head.writeUInt32LE(raw.length, 18); head.writeUInt16LE(n.length, 22);
  const tail = Buffer.alloc(14); tail.writeUInt32LE(at, 10);
  list.push(Buffer.from('PK\x01\x02\x14\0'), head, tail, n);
  parts.push(Buffer.from('PK\x03\x04'), head, n, packed);
  at += 4 + 26 + n.length + packed.length;
}
const listed = Buffer.concat(list), end = Buffer.alloc(22);
end.write('PK\x05\x06'); end.writeUInt16LE(files.length, 8); end.writeUInt16LE(files.length, 10); end.writeUInt32LE(listed.length, 12); end.writeUInt32LE(at, 16);
const own = fs.readFileSync(setup), trailer = Buffer.alloc(16);
trailer.write('FLIXDESK'); trailer.writeBigUInt64LE(BigInt(own.length), 8);
fs.writeFileSync(out, Buffer.concat([own, ...parts, listed, end, trailer]));
console.log(out, (fs.statSync(out).size / 1048576).toFixed(1) + ' MB');
