/**
 * Phiên bản ngữ nghĩa của snapshot mô phỏng.
 *
 * 1 — trước P3: civ_fields bị nhân FIELD_PRESERVATION_RATE (0.4) nên thấp hơn công
 *     thức ~60%; attractor đo khoảng cách theo hiệu số ID zone.
 * 2 — sau P3, trước P2: civ_fields là đại lượng phái sinh thuần; attractor đo bằng
 *     BFS trên đồ thị.
 * 3 — sau P2: entropy có sink vô điều kiện. Trước đó mọi zone ghim ở trần 1.0 từ
 *     khoảng tick 330 trở đi; giờ nó ngồi ở cân bằng drift/lambda (~0.02–0.37).
 *
 * Biểu đồ bắc qua ranh giới sẽ có một bậc nhảy không phải do động lực học.
 */
export const CURRENT_SCHEMA_VERSION = 3;

/** Mô tả từng ranh giới phiên bản liền kề, dùng để dựng thông điệp cảnh báo. */
const BOUNDARY_DESCRIPTIONS: Record<string, string> = {
  '1-2': 'civ_fields trước đây bị suy giảm khoảng 60% so với công thức hiện tại.',
  '2-3':
    'entropy trước đây ghim ở trần 1.0 từ khoảng tick 330 trở đi; giờ nó ngồi ở ' +
    'cân bằng drift/lambda (~0.02–0.37).',
};

/** Dãy snapshot có trộn nhiều phiên bản ngữ nghĩa hay không. */
export function spansSchemaBoundary(versions: number[]): boolean {
  if (versions.length === 0) return false;
  const first = versions[0];
  return versions.some((v) => v !== first);
}

/** Thông điệp cảnh báo cho người xem, hoặc null nếu không cần cảnh báo. */
export function schemaBoundaryMessage(versions: number[]): string | null {
  if (!spansSchemaBoundary(versions)) return null;

  const unique = Array.from(new Set(versions)).sort((a, b) => a - b);
  const min = unique[0];
  const max = unique[unique.length - 1];

  const crossed: string[] = [];
  for (let v = min; v < max; v++) {
    const description = BOUNDARY_DESCRIPTIONS[`${v}-${v + 1}`];
    if (description) crossed.push(description);
  }

  const detail = crossed.length > 0 ? crossed.join(' ') : '';
  return (
    `Dải dữ liệu này bắc qua thay đổi ngữ nghĩa: ${detail} ` +
    'Bậc nhảy trên biểu đồ không phản ánh biến động thật của mô phỏng.'
  );
}
