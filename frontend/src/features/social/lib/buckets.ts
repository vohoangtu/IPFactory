export function opinionBuckets(values: number[]): { name: string; count: number }[] {
  const names = ['0–0.2', '0.2–0.4', '0.4–0.6', '0.6–0.8', '0.8–1'];
  const counts = [0, 0, 0, 0, 0];
  for (const value of values) {
    const index = Math.min(4, Math.max(0, Math.floor(value / 0.2)));
    counts[index] += 1;
  }
  return names.map((name, index) => ({ name, count: counts[index] }));
}
