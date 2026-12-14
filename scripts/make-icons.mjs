// Sinh icon OfficeKit: chồng tài liệu không nền — tờ đỏ (PDF), tờ xanh (Word), tờ trắng gấp góc viền tối phía trước.
// Chạy: node scripts/make-icons.mjs  (npm run icons)
// Ghi ra src-tauri/icons/* (ico, png, icns) và public/favicon.png. Vẽ bằng code, không cần file thiết kế.
import { deflateSync } from "node:zlib";
import { writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dirname, "..");
const SS = 4; // supersample để khử răng cưa

const RED = [0xe5, 0x48, 0x4d];
const BLUE = [0x3b, 0x86, 0xf5];
const EDGE = [0x2b, 0x34, 0x45];
const FOLD = [0xc9, 0xd9, 0xf6];
const LINE = [0x9a, 0xa8, 0xc0];

/* ── Hình học (toạ độ chuẩn hoá 0..1) ─────────── */

/** Hình chữ nhật bo góc: tâm (cx, cy), nửa cạnh (hw, hh), bán kính r → khoảng cách có dấu. */
const box = (x, y, cx, cy, hw, hh, r) => {
  const qx = Math.abs(x - cx) - (hw - r);
  const qy = Math.abs(y - cy) - (hh - r);
  return Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - r;
};

const capsule = (x, y, ax, ay, bx, by, w) => {
  // Khoảng cách tới đoạn thẳng AB, trừ nửa độ dày.
  const pax = x - ax, pay = y - ay, bax = bx - ax, bay = by - ay;
  const t = Math.max(0, Math.min(1, (pax * bax + pay * bay) / (bax * bax + bay * bay || 1)));
  return Math.hypot(pax - bax * t, pay - bay * t) - w;
};

// Khử răng cưa bằng trung bình SS×SS mẫu, nên ở đây chỉ cần cắt cứng.
const hit = (d) => (d <= 0 ? 1 : 0);

/** Hình chữ nhật bo góc xoay `deg` độ quanh tâm của nó. */
const rbox = (x, y, cx, cy, hw, hh, r, deg) => {
  const a = (-deg * Math.PI) / 180, dx = x - cx, dy = y - cy;
  return box(cx + dx * Math.cos(a) - dy * Math.sin(a), cy + dx * Math.sin(a) + dy * Math.cos(a), cx, cy, hw, hh, r);
};

/** Vẽ icon ở độ phân giải S (đã supersample), trả mảng RGBA 8-bit. Toạ độ thiết kế 0..100 (docs/logo/c-variants.html, C0). */
function render(S) {
  const N = S * SS;
  const buf = new Float64Array(N * N * 4); // RGBA, đã nhân trước alpha
  const small = S <= 24; // icon nhỏ: bỏ dòng chữ, viền dày hơn cho khỏi nhoè
  const half = small ? 3.2 : 1.75; // nửa độ dày viền giấy trước

  for (let py = 0; py < N; py++) {
    const y = ((py + 0.5) / N) * 100;
    for (let px = 0; px < N; px++) {
      const x = ((px + 0.5) / N) * 100;
      const i = (py * N + px) * 4;
      const over = (rgb, a) => {
        if (a <= 0) return;
        buf[i] = (rgb[0] / 255) * a + buf[i] * (1 - a);
        buf[i + 1] = (rgb[1] / 255) * a + buf[i + 1] * (1 - a);
        buf[i + 2] = (rgb[2] / 255) * a + buf[i + 2] * (1 - a);
        buf[i + 3] = a + buf[i + 3] * (1 - a);
      };

      // Không nền: tờ đỏ (PDF) sau cùng, tờ xanh (Word) giữa.
      over(RED, hit(rbox(x, y, 65, 37, 25, 33, 7, 12)));
      over(BLUE, hit(rbox(x, y, 52, 43, 25, 33, 7, 4)));

      // Tờ trước: x 12..64, y 16..94, cắt góc trên phải theo đường chéo (50,16)→(64,30); viền tối.
      const diag = (x - 50 - (y - 16)) / Math.SQRT2; // > 0: phía góc bị cắt
      const doc = Math.max(box(x, y, 38, 55, 26, 39, 6), diag);
      over(EDGE, hit(doc - half));
      over([255, 255, 255], hit(doc + half));

      // Nếp gấp: tam giác (50,16) (50,30) (64,30), viền tối.
      const fold = Math.max(50 - x, y - 30, diag);
      over(EDGE, hit(fold - half));
      over(FOLD, hit(fold + half));

      // Dòng chữ.
      if (!small) {
        for (const [ly, lr] of [[48, 54], [60, 54], [72, 42]]) over(LINE, hit(capsule(x, y, 22, ly, lr, ly, 2.5)));
      }
    }
  }

  // Thu nhỏ SS×SS (cộng alpha đã nhân trước) → S×S.
  const out = Buffer.alloc(S * S * 4);
  for (let y = 0; y < S; y++) {
    for (let x = 0; x < S; x++) {
      let r = 0, g = 0, b = 0, a = 0;
      for (let sy = 0; sy < SS; sy++) {
        for (let sx = 0; sx < SS; sx++) {
          const i = ((y * SS + sy) * N + (x * SS + sx)) * 4;
          r += buf[i]; g += buf[i + 1]; b += buf[i + 2]; a += buf[i + 3];
        }
      }
      const o = (y * S + x) * 4;
      if (a > 0) {
        out[o] = Math.round((r / a) * 255);
        out[o + 1] = Math.round((g / a) * 255);
        out[o + 2] = Math.round((b / a) * 255);
      }
      out[o + 3] = Math.round((a / (SS * SS)) * 255);
    }
  }
  return out;
}

/* ── PNG ──────────────────────────────────────── */

const CRC = (() => {
  const t = new Int32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c;
  }
  return (buf) => {
    let c = -1;
    for (const b of buf) c = t[(c ^ b) & 0xff] ^ (c >>> 8);
    return (c ^ -1) >>> 0;
  };
})();

function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(CRC(td));
  return Buffer.concat([len, td, crc]);
}

function png(S, rgba) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(S, 0);
  ihdr.writeUInt32BE(S, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // RGBA
  // 10,11,12 = 0 (deflate, không filter, không interlace)
  const raw = Buffer.alloc(S * (S * 4 + 1)); // mỗi dòng có 1 byte filter = 0
  for (let y = 0; y < S; y++) {
    raw[y * (S * 4 + 1)] = 0;
    rgba.copy(raw, y * (S * 4 + 1) + 1, y * S * 4, (y + 1) * S * 4);
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", ihdr),
    chunk("IDAT", deflateSync(raw, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

/* ── ICO (các entry là PNG nhúng, Windows Vista+ đọc được) ── */

function ico(entries) {
  const head = Buffer.alloc(6);
  head.writeUInt16LE(0, 0);
  head.writeUInt16LE(1, 2); // 1 = icon
  head.writeUInt16LE(entries.length, 4);
  const dir = Buffer.alloc(16 * entries.length);
  let offset = head.length + dir.length;
  entries.forEach(({ size, data }, i) => {
    const o = i * 16;
    dir[o] = size >= 256 ? 0 : size;
    dir[o + 1] = size >= 256 ? 0 : size;
    dir[o + 2] = 0; // palette
    dir[o + 3] = 0;
    dir.writeUInt16LE(1, o + 4); // planes
    dir.writeUInt16LE(32, o + 6); // bpp
    dir.writeUInt32LE(data.length, o + 8);
    dir.writeUInt32LE(offset, o + 12);
    offset += data.length;
  });
  return Buffer.concat([head, dir, ...entries.map((e) => e.data)]);
}

/* ── ICNS (macOS; mỗi entry là PNG nhúng, macOS 10.7+ đọc được) ── */

function icns(entries) {
  // entries: [{ type: "ic07", data }]. Mỗi entry: type (4) + length (4, tính cả 8 byte) + data.
  const parts = [];
  for (const { type, data } of entries) {
    const head = Buffer.alloc(8);
    head.write(type, 0, 4, "ascii");
    head.writeUInt32BE(data.length + 8, 4);
    parts.push(head, data);
  }
  const body = Buffer.concat(parts);
  const head = Buffer.alloc(8);
  head.write("icns", 0, 4, "ascii");
  head.writeUInt32BE(body.length + 8, 4);
  return Buffer.concat([head, body]);
}

/* ── Ghi file ─────────────────────────────────── */

const SIZES = [16, 24, 32, 48, 64, 128, 256];
const entries = SIZES.map((size) => ({ size, data: png(size, render(size)) }));

const out = (name) => join(ROOT, "src-tauri/icons", name);
mkdirSync(join(ROOT, "src-tauri/icons"), { recursive: true });

// Windows
writeFileSync(out("icon.ico"), ico(entries));
writeFileSync(join(ROOT, "public/favicon.png"), entries.at(-1).data);

// Linux (Tauri đọc bộ PNG chuẩn này)
const pngAt = (size) => png(size, render(size));
writeFileSync(out("32x32.png"), pngAt(32));
writeFileSync(out("128x128.png"), pngAt(128));
writeFileSync(out("128x128@2x.png"), pngAt(256));
writeFileSync(out("icon.png"), pngAt(512));

// macOS (.icns nhúng PNG, đủ kích thước cho Dock/Retina)
writeFileSync(
  out("icon.icns"),
  icns([
    { type: "ic07", data: pngAt(128) }, // 128×128
    { type: "ic08", data: pngAt(256) }, // 256×256
    { type: "ic09", data: pngAt(512) }, // 512×512
  ]),
);

console.log(`Đã ghi icon.ico (${SIZES.join(", ")}), PNG 32/128/256/512, icon.icns, public/favicon.png`);
