/**
 * Phiên bản ngữ nghĩa của snapshot mô phỏng.
 *
 * 1 — trước P3: civ_fields bị nhân FIELD_PRESERVATION_RATE (0.4) nên thấp hơn công
 *     thức ~60%; attractor đo khoảng cách theo hiệu số ID zone.
 * 2 — sau P3: civ_fields là đại lượng phái sinh thuần; attractor đo bằng BFS trên đồ thị.
 *
 * Biểu đồ bắc qua ranh giới sẽ có một bậc nhảy không phải do động lực học.
 */
export const CURRENT_SCHEMA_VERSION = 2;

/** Dãy snapshot có trộn nhiều phiên bản ngữ nghĩa hay không. */
export function spansSchemaBoundary(versions: number[]): boolean {
  if (versions.length === 0) return false;
  const first = versions[0];
  return versions.some((v) => v !== first);
}

/** Thông điệp cảnh báo cho người xem, hoặc null nếu không cần cảnh báo. */
export function schemaBoundaryMessage(versions: number[]): string | null {
  if (!spansSchemaBoundary(versions)) return null;
  return (
    'Dải dữ liệu này bắc qua thay đổi ngữ nghĩa: civ_fields trước đây bị suy giảm ' +
    'khoảng 60%. Bậc nhảy trên biểu đồ không phản ánh biến động thật của mô phỏng.'
  );
}
