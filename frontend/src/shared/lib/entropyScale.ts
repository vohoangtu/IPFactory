/**
 * Thang hiển thị cho entropy, dưới ngữ nghĩa sau P2.
 *
 * ĐO ĐƯỢC (2026-08-07, genome mặc định đang chạy, kernel thật, ring 8 zone — cùng fixture
 * với engine/worldos-core/tests/heterogeneity.rs, không Ruler): entropy KHÔNG ngồi thấp như
 * ghi chú cuối P2 nói. Nó CHUYỂN PHA TRỄ — 8/10 seed giữ quanh 0.05–0.15 suốt ~1000 tick rồi
 * leo lên trần 0.93–0.97 và nằm đó; 2/10 seed đi ngược, về ~0.02. Con số "[0.02, 0.37]" trong
 * ghi chú đó thuộc về genome Task 5 (trung tâm lưới λ×κ), không phải genome đang chạy.
 *
 * Hệ quả: ngưỡng 0.3/0.7 vẫn đúng và vẫn kích hoạt. Cái thiếu là (a) độ phân giải khi entropy
 * sống trong 0.01–0.15, và (b) một tín hiệu báo trước, vì chuyển pha chỉ mất ~500 tick.
 *
 * NGƯỠNG DỐC đo trên đúng dải sẽ dùng nó (global_entropy < 0.3), n = 278 cửa sổ tiền-chuyển-pha
 * / 14982 cửa sổ yên, "tiền-chuyển-pha" = vượt 0.7 trong 300 tick kế tiếp:
 *
 *   cửa sổ 100 tick, 0.0002/tick → bắt được 78.1%, báo nhầm 14.4%   ← chọn
 *   cửa sổ 100 tick, 0.0003/tick → 65.5% / 8.6%
 *   cửa sổ 250 tick, 0.0002/tick → 48.2% / 6.6%
 *
 * Hai phân bố CHỒNG NHAU: trung vị tiền-chuyển-pha 0.000401 so với 0.000008 của cửa sổ yên,
 * nhưng p95 của cửa sổ yên là 0.000435 — trên cả trung vị kia. Không ngưỡng nào vừa nhạy vừa
 * sạch. Chọn recall vì hai loại lỗi không cùng giá: bỏ sót một chuyển pha là mất toàn bộ giá
 * trị của tín hiệu, còn báo nhầm chỉ là một chấm amber cạnh con số thật.
 *
 * Chi tiết phép đo: docs/superpowers/specs/2026-08-07-entropy-ui-rescale-design.md
 */

/** Cửa sổ đo dốc, tính bằng tick. */
export const SLOPE_WINDOW_TICKS = 100;

/** Trên mức này thì coi là đang leo về phía chuyển pha. */
export const CLIMB_SLOPE_THRESHOLD = 0.0002;

/** Trần trục tối thiểu — dưới mức này thì giãn trục chỉ khuếch đại nhiễu. */
const AXIS_MIN_HEADROOM = 0.05;

/** Khoảng đệm trên đỉnh dữ liệu. */
const AXIS_PADDING = 1.15;

/** Từ mức này coi như đã chạm trần; ghim trục về đúng 1.0. */
const CEILING = 0.99;

/**
 * Nhãn cho một vạch trục entropy.
 *
 * Trục thích ứng sinh ra cận thô: `0.2299 × 1.15 = 0.264385`, `0.0547 × 1.15 = 0.0629999…`.
 * Recharts in nguyên chuỗi đó lên trục, và nó bị cắt — đo được trên stack đã deploy
 * (2026-08-07): vạch `0.0629999…` hiển thị thành `9999999`, trông như một giá trị vô nghĩa.
 *
 * Ba chữ số thập phân đủ cho cả hai chế độ đo được: dải yên (0.01–0.15) vẫn phân biệt được,
 * và dải trần (0.93–0.97) không mất thông tin nào đáng kể.
 */
export function formatEntropyTick(value: number): string {
  if (!Number.isFinite(value)) return '';
  // `parseFloat` bỏ số 0 thừa ở đuôi: 0.050 → "0.05", 1.000 → "1".
  return String(parseFloat(value.toFixed(3)));
}

export type EntropyStatus = 'calm' | 'climbing' | 'elevated' | 'critical';

export interface EntropyPoint {
  tick: number;
  entropy: number;
}

/**
 * Miền trục Y cho biểu đồ entropy.
 *
 * Trục cố định [0,1] không sai về DẢI — entropy thật dùng gần hết [0,1] — nhưng ở chế độ thấp
 * nó nén mọi diễn biến vào 15% đáy khung. Trục thích ứng đổi lại: hai lần xem khác nhau không
 * so trực tiếp được, nên chỗ gọi PHẢI ghi nhãn dải hiện tại.
 */
export function entropyAxisDomain(values: number[]): [number, number] {
  const finite = values.filter((v) => Number.isFinite(v));
  if (finite.length === 0) return [0, AXIS_MIN_HEADROOM];

  const max = Math.max(...finite);
  if (max >= CEILING) return [0, 1];

  // Kẹp trần ở 1.0: entropy không thể vượt 1, nhưng với max trong (0.87, 0.99),
  // max * AXIS_PADDING (1.15) cho ra 1.0005–1.1385 — đúng dải trần đo được (0.93–0.97)
  // của 8/10 seed. Không kẹp thì tiêu đề trục hiện "0–1.09" cho một đại lượng bị chặn
  // ở 1, và mục đích của CEILING (giữ "đang ở trần" đọc được là trần) bị vô hiệu hoá
  // đúng chỗ nó cần hoạt động nhất.
  return [0, Math.min(1, Math.max(AXIS_MIN_HEADROOM, max * AXIS_PADDING))];
}

/**
 * Dốc entropy mỗi tick trên xấp xỉ `window` tick gần nhất, hoặc `null` khi chuỗi chưa đủ dài.
 *
 * Trả `null` chứ không ngoại suy từ hai điểm: thiếu dữ liệu không phải bằng chứng của yên,
 * cũng không phải của đang leo.
 *
 * Điểm mốc `base` là điểm ĐO ĐƯỢC gần `last.tick - window` nhất — về một trong hai phía —
 * chứ không phải "điểm cuối cùng trước mốc đó". Với chuỗi tick liên tục hai cách chọn trùng
 * nhau; với chuỗi có khoảng trống (thiếu tick, feed downsample) thì "điểm cuối trước mốc" có
 * thể lùi rất xa về quá khứ, khiến `span` phình to vô căn cứ và pha loãng dốc xuống dưới
 * `CLIMB_SLOPE_THRESHOLD` dù dốc thật trong đúng `window` tick gần nhất đã vượt — mất đúng tín
 * hiệu mà module này được hiệu chuẩn để bắt. Chọn điểm gần nhất giới hạn sai số còn nửa chu kỳ
 * lấy mẫu, thay vì để nó không giới hạn.
 */
export function entropySlope(
  points: EntropyPoint[],
  window: number = SLOPE_WINDOW_TICKS,
): number | null {
  if (points.length < 2) return null;

  const sorted = [...points].sort((a, b) => a.tick - b.tick);
  const last = sorted[sorted.length - 1];
  const targetTick = last.tick - window;

  if (sorted[0].tick > targetTick) return null;

  let base = sorted[0];
  let bestDiff = Math.abs(base.tick - targetTick);
  for (const p of sorted) {
    const diff = Math.abs(p.tick - targetTick);
    if (diff < bestDiff) {
      base = p;
      bestDiff = diff;
    }
  }

  const span = last.tick - base.tick;
  if (span <= 0) return null;

  return (last.entropy - base.entropy) / span;
}

/**
 * Phân loại trạng thái entropy.
 *
 * Điều kiện `< 0.3` cho `climbing` KHÔNG tuỳ tiện: đó đúng là quần thể mà ngưỡng dốc được
 * hiệu chuẩn trên. Áp cùng ngưỡng đó cho vùng trên 0.3 là dùng một con số ngoài dải đã đo.
 */
export function entropyStatus(value: number, slope: number | null): EntropyStatus {
  if (value >= 0.7) return 'critical';
  if (value >= 0.3) return 'elevated';
  if (slope !== null && slope >= CLIMB_SLOPE_THRESHOLD) return 'climbing';
  return 'calm';
}
