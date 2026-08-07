import { describe, it, expect } from 'vitest';
import {
  SLOPE_WINDOW_TICKS,
  CLIMB_SLOPE_THRESHOLD,
  entropyAxisDomain,
  entropySlope,
  entropyStatus,
  formatEntropyTick,
  type EntropyPoint,
} from '@/shared/lib/entropyScale';

describe('formatEntropyTick', () => {
  // Trục thích ứng sinh ra cận thô (0.264385, 0.0629999…). Recharts in nguyên chuỗi đó lên
  // trục và nó bị cắt — đo được trên stack đã deploy: nhãn "0.0629999…" hiện ra thành "9999999".
  it('cắt đuôi dấu phẩy động thay vì in nguyên chuỗi thô', () => {
    expect(formatEntropyTick(0.0629999999999999)).toBe('0.063');
    expect(formatEntropyTick(0.264385)).toBe('0.264');
  });

  it('bỏ số 0 thừa ở đuôi để trục gọn', () => {
    expect(formatEntropyTick(0.05)).toBe('0.05');
    expect(formatEntropyTick(0)).toBe('0');
    expect(formatEntropyTick(1)).toBe('1');
  });

  it('không làm tròn giá trị rất nhỏ thành 0 — thế giới khoẻ sống ở dải này', () => {
    expect(formatEntropyTick(0.0008)).not.toBe('0');
  });
});

/** Chuỗi có dốc ĐÚNG bằng `slope`/tick, dài `span` tick, kết thúc ở `end`. */
function series(end: number, slope: number, span: number) {
  const points = [];
  for (let i = span; i >= 0; i -= 1) {
    points.push({ tick: 1000 - i, entropy: end - slope * i });
  }
  return points;
}

describe('entropyAxisDomain', () => {
  it('giãn trục theo dữ liệu ở chế độ thấp', () => {
    // max 0.12 → trần 0.138, không phải 1.0
    expect(entropyAxisDomain([0.02, 0.09, 0.12])).toEqual([0, 0.12 * 1.15]);
  });

  it('giữ sàn 0.05 để thế giới khoẻ không bị phóng đại thành răng cưa', () => {
    expect(entropyAxisDomain([0.001, 0.004, 0.006])).toEqual([0, 0.05]);
  });

  it('ghim đúng 1.0 khi dữ liệu chạm trần, để trần vẫn đọc được là trần', () => {
    expect(entropyAxisDomain([0.4, 0.93, 0.995])).toEqual([0, 1]);
  });

  it('kẹp trần trục ở 1.0 khi max nằm trong (0.87, 0.99) — đúng dải trần đo được của 8/10 seed', () => {
    // max = 0.95 < CEILING (0.99) nên rơi vào nhánh padding: 0.95 * 1.15 = 1.0925.
    // Không kẹp thì trục vượt 1.0 cho một đại lượng không thể vượt 1 — đúng bug Finding 1.
    expect(entropyAxisDomain([0.95])).toEqual([0, 1]);
    expect(entropyAxisDomain([0.9])).toEqual([0, 1]);
  });

  it('dữ liệu rỗng cho trục tối thiểu chứ không phải NaN', () => {
    expect(entropyAxisDomain([])).toEqual([0, 0.05]);
  });

  it('bỏ qua giá trị không hữu hạn', () => {
    // Viết `0.1 * 1.15` chứ không phải `0.115`: trong dấu phẩy động IEEE-754 chúng KHÁC nhau
    // (0.11499999999999999), nên hằng viết tay sẽ làm test đỏ vì lý do không liên quan đến code.
    expect(entropyAxisDomain([0.1, Number.NaN, Number.POSITIVE_INFINITY])).toEqual([0, 0.1 * 1.15]);
  });
});

describe('entropySlope', () => {
  it('trả null khi chuỗi ngắn hơn cửa sổ — không suy từ hai điểm', () => {
    expect(entropySlope(series(0.2, 0.0005, 40))).toBeNull();
  });

  it('trả null khi chỉ có một điểm', () => {
    expect(entropySlope([{ tick: 900, entropy: 0.2 }])).toBeNull();
  });

  it('đo đúng dốc mỗi tick trên cửa sổ', () => {
    const slope = entropySlope(series(0.25, 0.0005, SLOPE_WINDOW_TICKS));
    expect(slope).not.toBeNull();
    expect(slope!).toBeCloseTo(0.0005, 6);
  });

  it('dốc âm khi entropy đang giảm', () => {
    const slope = entropySlope(series(0.05, -0.0003, SLOPE_WINDOW_TICKS));
    expect(slope!).toBeCloseTo(-0.0003, 6);
  });

  it('không phụ thuộc thứ tự đầu vào', () => {
    const asc = series(0.25, 0.0005, SLOPE_WINDOW_TICKS);
    const desc = [...asc].reverse();
    expect(entropySlope(desc)).toBeCloseTo(entropySlope(asc)!, 9);
  });

  it('khoảng trống lớn ngay trước mốc cửa sổ không được pha loãng dốc — chọn điểm gần mốc nhất, không phải điểm cuối trước mốc', () => {
    // entropy phẳng ở 0 cho tới tick 900, rồi leo đúng 0.0003/tick từ 900 tới 1000 (last).
    // targetTick = 1000 - 100 = 900. Điểm đo gần nhất *trước* 900 là tick 500 (cách 400 tick,
    // vì mọi tick từ 500 đến 900 đều bị thiếu — một khoảng trống lớn, ví dụ feed downsample).
    // Điểm đo gần nhất *sau* 900 là tick 910 (chỉ cách 10 tick).
    //
    // Quy tắc cũ "điểm cuối cùng trước mốc" sẽ neo vào tick 500 → span = 500 tick, pha loãng
    // dốc thật (0.0003) xuống còn 0.00006 — dưới CLIMB_SLOPE_THRESHOLD, bỏ sót đúng tín hiệu
    // leo mà module này được hiệu chuẩn để bắt. Quy tắc "điểm gần mốc nhất" neo vào tick 910
    // → span = 90 tick, đo đúng dốc thật.
    const points: EntropyPoint[] = [
      { tick: 500, entropy: 0 },
      { tick: 910, entropy: 0.0003 * 10 },
      { tick: 1000, entropy: 0.0003 * 100 },
    ];

    const slope = entropySlope(points);
    expect(slope).not.toBeNull();
    expect(slope!).toBeCloseTo(0.0003, 6);
    expect(slope!).toBeGreaterThanOrEqual(CLIMB_SLOPE_THRESHOLD);
  });

  it('chuỗi lấy mẫu không đều (khoảng cách tick thay đổi) vẫn đo đúng dốc trong cửa sổ gần mốc', () => {
    // Cùng cấu trúc phẳng-rồi-leo (0 tới tick 900, leo 0.0003/tick sau đó), nhưng lấy mẫu ở
    // các tick cách nhau không đều: 500, 560, 630, 710, 780, 845 (mọi khoảng cách khác nhau,
    // không có tick nào bị lặp lại đều đặn), rồi tới 921, 949, 972, 991, 1000 sau khoảng trống
    // quanh mốc 900. Điểm gần mốc 900 nhất là tick 921 (cách 21), không phải tick 845 (cách 55).
    const points: EntropyPoint[] = [500, 560, 630, 710, 780, 845, 921, 949, 972, 991, 1000].map(
      (tick) => ({
        tick,
        entropy: tick <= 900 ? 0 : 0.0003 * (tick - 900),
      }),
    );

    const slope = entropySlope(points);
    expect(slope).not.toBeNull();
    expect(slope!).toBeCloseTo(0.0003, 6);
    expect(slope!).toBeGreaterThanOrEqual(CLIMB_SLOPE_THRESHOLD);
  });
});

describe('entropyStatus', () => {
  it('trần là critical', () => {
    expect(entropyStatus(0.95, null)).toBe('critical');
    expect(entropyStatus(0.7, 0.001)).toBe('critical');
  });

  it('dải giữa là elevated, bất kể dốc', () => {
    expect(entropyStatus(0.5, 0.01)).toBe('elevated');
    expect(entropyStatus(0.3, null)).toBe('elevated');
  });

  it('dải thấp mà đang leo thì báo climbing', () => {
    expect(entropyStatus(0.12, CLIMB_SLOPE_THRESHOLD)).toBe('climbing');
    expect(entropyStatus(0.12, 0.0009)).toBe('climbing');
  });

  it('ngay dưới ngưỡng vẫn là calm — ghim đúng biên', () => {
    expect(entropyStatus(0.12, CLIMB_SLOPE_THRESHOLD - 1e-9)).toBe('calm');
  });

  it('dải thấp, dốc âm hoặc phẳng là calm', () => {
    expect(entropyStatus(0.03, -0.0004)).toBe('calm');
    expect(entropyStatus(0.03, 0)).toBe('calm');
  });

  it('thiếu dữ liệu dốc thì KHÔNG suy ra climbing, nhưng dải giá trị vẫn áp dụng', () => {
    expect(entropyStatus(0.12, null)).toBe('calm');
    expect(entropyStatus(0.85, null)).toBe('critical');
  });
});
