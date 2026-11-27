import fs from 'node:fs';
import zlib from 'node:zlib';

fs.mkdirSync('src-tauri/icons', { recursive: true });

function crc32(buf) {
  let c = -1;
  for (let i = 0; i < buf.length; i++) {
    c ^= buf[i];
    for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
  }
  return (c ^ -1) >>> 0;
}

function pngChunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length, 0);
  const t = Buffer.from(type, 'ascii');
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([t, data])), 0);
  return Buffer.concat([len, t, data, crc]);
}

function makePng(size) {
  const raw = Buffer.alloc(size * (1 + size * 4));
  for (let y = 0; y < size; y++) {
    const row = y * (1 + size * 4);
    raw[row] = 0;
    for (let x = 0; x < size; x++) {
      const idx = row + 1 + x * 4;
      const nx = x / size;
      const ny = y / size;
      const dx = Math.abs(nx - 0.5);
      const dy = Math.abs(ny - 0.5);
      const inBox = dx < 0.44 && dy < 0.44;
      const inArrow =
        (Math.abs(ny - 0.5) < 0.065 && nx > 0.25 && nx < 0.72) ||
        (nx > 0.52 && nx < 0.75 && Math.abs(Math.abs(ny - 0.5) - (0.74 - nx)) < 0.075) ||
        (nx > 0.24 && nx < 0.34 && ny > 0.28 && ny < 0.72);
      if (!inBox) {
        raw[idx] = 0;
        raw[idx + 1] = 0;
        raw[idx + 2] = 0;
        raw[idx + 3] = 0;
      } else if (inArrow) {
        raw[idx] = 248;
        raw[idx + 1] = 251;
        raw[idx + 2] = 255;
        raw[idx + 3] = 255;
      } else {
        raw[idx] = 2;
        raw[idx + 1] = 132;
        raw[idx + 2] = 199;
        raw[idx + 3] = 255;
      }
    }
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;
  const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  return Buffer.concat([
    sig,
    pngChunk('IHDR', ihdr),
    pngChunk('IDAT', zlib.deflateSync(raw)),
    pngChunk('IEND', Buffer.alloc(0)),
  ]);
}

const p32 = makePng(32);
const p128 = makePng(128);
const p256 = makePng(256);
fs.writeFileSync('src-tauri/icons/32x32.png', p32);
fs.writeFileSync('src-tauri/icons/128x128.png', p128);
fs.writeFileSync('src-tauri/icons/128x128@2x.png', p256);
fs.writeFileSync('src-tauri/icons/icon.png', p256);

const icoHeader = Buffer.alloc(6 + 16);
icoHeader.writeUInt16LE(0, 0);
icoHeader.writeUInt16LE(1, 2);
icoHeader.writeUInt16LE(1, 4);
icoHeader[6] = 32;
icoHeader[7] = 32;
icoHeader[8] = 0;
icoHeader[9] = 0;
icoHeader.writeUInt16LE(1, 10);
icoHeader.writeUInt16LE(32, 12);
icoHeader.writeUInt32LE(p32.length, 14);
icoHeader.writeUInt32LE(22, 18);
fs.writeFileSync('src-tauri/icons/icon.ico', Buffer.concat([icoHeader, p32]));
console.log('Generated cross-platform icons in src-tauri/icons/');
