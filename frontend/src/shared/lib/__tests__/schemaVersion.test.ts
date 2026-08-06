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
});
