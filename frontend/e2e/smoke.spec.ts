import { expect, test } from '@playwright/test';

test('trang chủ hiện WorldOS', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'WorldOS' })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Đài quan sát' })).toBeVisible();
});
