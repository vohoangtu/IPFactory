import { describe, it, expect } from 'vitest';
import {
  SLOPE_WINDOW_TICKS,
  CLIMB_SLOPE_THRESHOLD,
  entropyAxisDomain,
  entropySlope,
  entropyStatus,
} from '@/shared/lib/entropyScale';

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
