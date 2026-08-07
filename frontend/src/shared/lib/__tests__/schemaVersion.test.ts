import { describe, it, expect } from 'vitest';
import {
  CURRENT_SCHEMA_VERSION,
  spansSchemaBoundary,
  schemaBoundaryMessage,
} from '@/shared/lib/schemaVersion';

describe('schemaVersion', () => {
  it('phiên bản hiện tại là 3', () => {
    expect(CURRENT_SCHEMA_VERSION).toBe(3);
  });

  it('không báo ranh giới khi mọi snapshot cùng phiên bản', () => {
    expect(spansSchemaBoundary([2, 2, 2])).toBe(false);
    expect(spansSchemaBoundary([1, 1])).toBe(false);
    expect(spansSchemaBoundary([3, 3])).toBe(false);
  });

  it('báo ranh giới khi trộn hai phiên bản', () => {
    expect(spansSchemaBoundary([1, 1, 2, 2])).toBe(true);
    expect(spansSchemaBoundary([2, 2, 3, 3])).toBe(true);
  });

  it('mảng rỗng không phải ranh giới', () => {
    expect(spansSchemaBoundary([])).toBe(false);
  });

  it('sinh thông điệp khi bắc qua ranh giới 1→2', () => {
    expect(schemaBoundaryMessage([1, 2])).toContain('civ_fields');
    expect(schemaBoundaryMessage([2, 2])).toBeNull();
  });

  it('sinh thông điệp khi bắc qua ranh giới 2→3', () => {
    expect(schemaBoundaryMessage([2, 3])).toContain('entropy');
    expect(schemaBoundaryMessage([3, 3])).toBeNull();
  });

  it('mô tả ranh giới 2→3 không dùng lại con số đã bị bác bỏ', () => {
    const msg = schemaBoundaryMessage([2, 3]);
    expect(msg).not.toBeNull();
    // "0.02–0.37" là số của genome Task 5, không phải genome đang chạy.
    expect(msg).not.toContain('0.37');
    expect(msg).toContain('chuyển pha');
  });

  // Dải nhiều bước: vũ trụ có từ trước P3 mà vẫn đang chạy có snapshot v1 lẫn v3. Bản
  // trước tra thẳng khoá '1-3', trượt, và trả về chi tiết rỗng — thông điệp có dấu hai
  // chấm lơ lửng và không nói vũ trụ đã bắc qua thay đổi nào.
  it('mô tả CẢ HAI ranh giới khi dải bắc qua 1→3', () => {
    const msg = schemaBoundaryMessage([1, 3]);
    expect(msg).not.toBeNull();
    expect(msg).toContain('civ_fields');
    expect(msg).toContain('entropy');
    expect(msg).not.toContain(':  ');
    expect(msg).not.toMatch(/:\s*Bậc nhảy/);
  });

  it('dải 1→3 nói đúng những thứ dải 1→2 nói, cộng thêm', () => {
    const twoHop = schemaBoundaryMessage([1, 2, 3]);
    const oneHop = schemaBoundaryMessage([1, 2]);
    expect(oneHop).not.toBeNull();
    // Mọi mô tả của bước đầu vẫn còn nguyên trong thông điệp hai bước.
    expect(twoHop).toContain('civ_fields trước đây bị suy giảm khoảng 60%.');
    expect(twoHop!.length).toBeGreaterThan(oneHop!.length);
  });

  // Phiên bản chưa có trong bảng mô tả: vẫn cảnh báo, nhưng không được đẻ ra dấu hai
  // chấm rỗng. Đây là chế độ hỏng mà dải 1→3 mắc phải trước khi sửa.
  it('ranh giới chưa có mô tả vẫn cảnh báo mà không có dấu hai chấm lơ lửng', () => {
    const msg = schemaBoundaryMessage([7, 9]);
    expect(msg).not.toBeNull();
    expect(msg).not.toContain(':');
    expect(msg).toContain('v7 → v9');
    expect(msg).toContain('Bậc nhảy trên biểu đồ');
  });
});
