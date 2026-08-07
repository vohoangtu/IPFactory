/**
 * Phiên bản ngữ nghĩa của snapshot mô phỏng.
 *
 * 1 — trước P3: civ_fields bị nhân FIELD_PRESERVATION_RATE (0.4) nên thấp hơn công
 *     thức ~60%; attractor đo khoảng cách theo hiệu số ID zone.
 * 2 — sau P3, trước P2: civ_fields là đại lượng phái sinh thuần; attractor đo bằng
 *     BFS trên đồ thị.
 * 3 — sau P2: entropy có sink vô điều kiện. Trước đó mọi zone ghim ở trần 1.0 từ
 *     khoảng tick 330 trở đi; giờ nó giữ thấp ~1000 tick rồi phần lớn thế giới CHUYỂN PHA
 *     lên trần (đo 2026-08-07: 8/10 seed), một số ít đi ngược về ~0.02.
 *
 * Biểu đồ bắc qua ranh giới sẽ có một bậc nhảy không phải do động lực học.
 */
export const CURRENT_SCHEMA_VERSION = 3;

/** Mô tả từng ranh giới phiên bản liền kề, dùng để dựng thông điệp cảnh báo. */
const BOUNDARY_DESCRIPTIONS: Record<string, string> = {
  '1-2': 'civ_fields trước đây bị suy giảm khoảng 60%.',
  '2-3':
    'entropy trước đây ghim ở trần 1.0 từ khoảng tick 330 trở đi; giờ nó giữ thấp ' +
    'khoảng một nghìn tick rồi thường chuyển pha lên trần.',
};

/** Dãy snapshot có trộn nhiều phiên bản ngữ nghĩa hay không. */
export function spansSchemaBoundary(versions: number[]): boolean {
  if (versions.length === 0) return false;
  const first = versions[0];
  return versions.some((v) => v !== first);
}

/**
 * Mô tả MỌI ranh giới liền kề mà dải `[min, max]` bắc qua.
 *
 * Bảng `BOUNDARY_DESCRIPTIONS` chỉ có khoá liền kề (`1-2`, `2-3`), nên tra thẳng
 * `` `${min}-${max}` `` chỉ trúng khi dải đúng một bước. Với `[1, 3]` — vũ trụ có từ
 * trước P3 mà vẫn đang chạy, tức thật sự tới được từ khi SCHEMA_VERSION lên 3 — nó trượt
 * và trả chuỗi rỗng, cho ra thông điệp có dấu hai chấm lơ lửng và không nói gì cả.
 *
 * P3 từng có một vòng lặp đa bước ở đây; Task 5b thay bằng tra một lần vì lúc đó chỉ có
 * hai phiên bản nên vòng lặp là mã thừa. Task 5b nâng SCHEMA_VERSION lên 3, và đó chính
 * là lúc bước nhảy ba phiên bản trở thành khả dĩ.
 */
function boundaryDetails(min: number, max: number): string[] {
  const details: string[] = [];
  for (let v = min; v < max; v += 1) {
    const detail = BOUNDARY_DESCRIPTIONS[`${v}-${v + 1}`];
    if (detail) details.push(detail);
  }
  return details;
}

/** Thông điệp cảnh báo cho người xem, hoặc null nếu không cần cảnh báo. */
export function schemaBoundaryMessage(versions: number[]): string | null {
  if (!spansSchemaBoundary(versions)) return null;

  const unique = Array.from(new Set(versions)).sort((a, b) => a - b);
  const min = unique[0];
  const max = unique[unique.length - 1];
  const details = boundaryDetails(min, max);
  const tail = 'Bậc nhảy trên biểu đồ không phản ánh biến động thật của mô phỏng.';

  // Không mô tả nào tra được (phiên bản tương lai chưa kịp thêm vào bảng) thì bỏ luôn dấu
  // hai chấm — cảnh báo vẫn đúng và vẫn hữu ích, chỉ là không có chi tiết.
  if (details.length === 0) {
    return `Dải dữ liệu này bắc qua thay đổi ngữ nghĩa (v${min} → v${max}). ${tail}`;
  }

  return `Dải dữ liệu này bắc qua thay đổi ngữ nghĩa: ${details.join(' ')} ${tail}`;
}
