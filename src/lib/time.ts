export const TIME_FORMAT_PRESETS = [
  {
    label: '标准斜杠 24h（推荐）',
    value: 'YYYY/MM/DD hh:mm:ss {timezone}',
  },
  {
    label: '紧凑无符号 24h（归档安全格式）',
    value: 'YYYYMMDD hhmmss {timezone}',
  },
  {
    label: 'ISO 风格 24h',
    value: 'YYYY-MM-DD hh:mm:ss {timezone}',
  },
  {
    label: '紧凑点分 24h',
    value: 'YYYY.MM.DD hh:mm:ss {timezone}',
  },
];

/**
 * Returns system local timezone in Z0 / E8 / W8 format.
 * JS getTimezoneOffset() returns minutes behind UTC (e.g., UTC+8 => -480).
 */
export function getLocalTimezoneCode(date: Date = new Date()): string {
  const offsetMins = -date.getTimezoneOffset();
  if (offsetMins === 0) return 'Z0';
  const dir = offsetMins > 0 ? 'E' : 'W';
  const absMins = Math.abs(offsetMins);
  const hours = Math.floor(absMins / 60);
  const rem = absMins % 60;
  if (rem === 0) return `${dir}${hours}`;
  const combined = +(hours + rem / 60).toFixed(2);
  return `${dir}${combined}`;
}

function pad2(n: number): string {
  return String(n).padStart(2, '0');
}

/**
 * Formats epoch milliseconds into 24-hour local time with {timezone} (Z0 / E8 / W8).
 */
export function formatTime(
  ms: number | null | undefined,
  pattern: string = 'YYYY/MM/DD hh:mm:ss {timezone}'
): string {
  if (ms === null || ms === undefined || Number.isNaN(ms)) return '—';
  const d = new Date(ms);
  const tz = getLocalTimezoneCode(d);
  return pattern
    .replace(/YYYY/g, String(d.getFullYear()))
    .replace(/MM/g, pad2(d.getMonth() + 1))
    .replace(/DD/g, pad2(d.getDate()))
    .replace(/hh/g, pad2(d.getHours()))
    .replace(/mm/g, pad2(d.getMinutes()))
    .replace(/ss/g, pad2(d.getSeconds()))
    .replace(/\{timezone\}/g, tz);
}

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes === null || bytes === undefined) return '—';
  if (bytes === 0) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  const idx = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  const val = bytes / Math.pow(1024, idx);
  return `${val >= 100 || idx === 0 ? val.toFixed(0) : val.toFixed(1)} ${units[idx]}`;
}

export function sourceLabel(source: string): string {
  switch (source) {
    case 'preset':
      return '预设';
    case 'auto':
      return '自动识别';
    case 'manual':
      return '手动添加';
    case 'ai':
      return 'AI 识别';
    case 'community':
      return '社区方案';
    default:
      return source || '自定义';
  }
}
