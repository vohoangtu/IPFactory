import { opinionBuckets } from './buckets';

test('opinionBuckets counts five bins', () => {
  const bins = opinionBuckets([0, 0.2, 0.5, 0.79, 1]);
  expect(bins.map((bin) => bin.count)).toEqual([1, 1, 1, 1, 1]);
});
