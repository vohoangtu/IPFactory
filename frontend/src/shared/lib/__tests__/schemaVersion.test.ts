import { describe, it, expect } from 'vitest';
import {
  CURRENT_SCHEMA_VERSION,
  spansSchemaBoundary,
  schemaBoundaryMessage,
} from '@/shared/lib/schemaVersion';

describe('schemaVersion', () => {
  it('phiên bản hiện tại là 2', () => {
    expect(CURRENT_SCHEMA_VERSION).toBe(2);
  });

  it('không báo ranh giới khi mọi snapshot cùng phiên bản', () => {
    expect(spansSchemaBoundary([2, 2, 2])).toBe(false);
    expect(spansSchemaBoundary([1, 1])).toBe(false);
  });

  it('báo ranh giới khi trộn hai phiên bản', () => {
    expect(spansSchemaBoundary([1, 1, 2, 2])).toBe(true);
  });

  it('mảng rỗng không phải ranh giới', () => {
    expect(spansSchemaBoundary([])).toBe(false);
  });

  it('sinh thông điệp khi bắc qua ranh giới', () => {
    expect(schemaBoundaryMessage([1, 2])).toContain('civ_fields');
    expect(schemaBoundaryMessage([2, 2])).toBeNull();
  });
});
